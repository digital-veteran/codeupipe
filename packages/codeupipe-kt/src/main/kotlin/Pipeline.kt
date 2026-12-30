// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

import kotlin.coroutines.cancellation.CancellationException
import kotlin.time.TimeSource

/**
 * PipelineOf runs steps in order, on data of the type P.
 *
 * A named pipeline is a class of your own that adds its steps when it is made. Its label is its name:
 *
 *     class PricingPipeline : Pipeline() {
 *         init {
 *             addFilter(DiscountFilter(0.1))
 *             addValve(AtLeastPredicate("qty", 10.0), MarkBulkFilter())
 *             addTap(AuditTap())
 *         }
 *     }
 *
 * Add the steps before the first run. A Pipeline can then be run from many threads at the same time, and each run writes
 * into a State of its own.
 */
open class PipelineOf<P : PipelineData<P>> {
    private val steps = ArrayList<Step<P>>()
    private val uses = HashMap<String, Int>()
    private val hooks = ArrayList<Watcher<P>>()
    private val runs = Runs()
    private var timing = false
    private var lineage = false

    fun addFilter(filter: FilterOf<P>) = push(labelOf(filter), Work.Sync(filter))

    fun addFilter(filter: AsyncFilterOf<P>) = push(labelOf(filter), Work.Async(filter))

    /** The filter runs only when the predicate is true. The label is that of the filter. */
    fun addValve(predicate: PredicateOf<P>, filter: FilterOf<P>) =
        push(labelOf(filter), Work.Valve(predicate, Work.Sync(filter)))

    fun addValve(predicate: PredicateOf<P>, filter: AsyncFilterOf<P>) =
        push(labelOf(filter), Work.Valve(predicate, Work.Async(filter)))

    fun addTap(tap: TapOf<P>) = push(labelOf(tap), Work.Observe(tap))

    fun addTap(tap: AsyncTapOf<P>) = push(labelOf(tap), Work.ObserveAsync(tap))

    /** The nested pipeline is one step, with a State of its own. */
    fun addPipeline(pipeline: PipelineOf<P>) {
        val plain = pipeline.javaClass == PipelineOf::class.java
        push(if (plain) "Pipeline" else labelOf(pipeline), Work.Nested(pipeline))
    }

    fun useHook(hook: HookOf<P>) {
        hooks.add(Watcher.Sync(hook))
    }

    fun useHook(hook: AsyncHookOf<P>) {
        hooks.add(Watcher.Async(hook))
    }

    /**
     * Turns timing (the time of each step, in State) and lineage (labels on the data) on or off. Both are off by default.
     * A type of your own keeps lineage only if it is [Stamped].
     */
    fun observe(timing: Boolean = true, lineage: Boolean = false) {
        this.timing = timing
        this.lineage = lineage
    }

    /** The label of each step, in order. */
    val labels: List<String> get() = steps.map { it.label }

    /** The State of the run that started last, once it has ended. */
    val state: State get() = runs.last()

    /**
     * Runs the steps in order on a copy of [input], and gives the result.
     *
     * An exception of a Filter stops the run: the Hooks see it, and run throws it. An exception of a Tap is recorded in
     * State and the run goes on. A pipeline with an async step or Hook is refused with [AsyncStepInSyncRun] before a step
     * runs.
     *
     * [state] is what the run writes into. A caller with more than one run at a time gives each run its own.
     */
    fun run(input: P, state: State = State()): P {
        firstAsync()?.let { throw AsyncStepInSyncRun(it) }
        return recorded(state) {
            drive(
                input.copy(),
                state,
                cancels = false,
                before = { step, payload -> hooks.forEach { it.now.before(step, payload) } },
                after = { step, payload -> hooks.forEach { it.now.after(step, payload) } },
                onError = { step, error, payload -> hooks.forEach { it.now.onError(step, error, payload) } },
                observe = { work, payload -> (work as Work.Observe).tap.observe(payload) },
                perform = { work, payload ->
                    if (work is Work.Nested) {
                        work.pipeline.run(payload)
                    } else {
                        (work as Work.Sync).filter.call(payload)
                        payload
                    }
                },
            )
        }
    }

    /**
     * The same run, for a pipeline with async steps or Hooks. It takes sync ones too, and runs one step at a time.
     *
     * The run ends when its coroutine is cancelled: a CancellationException is not a failure of a step, so no Hook is
     * told, and a Tap does not keep it.
     */
    suspend fun runAsync(input: P, state: State = State()): P = recorded(state) {
        drive(
            input.copy(),
            state,
            cancels = true,
            before = { step, payload -> for (hook in hooks) hook.before(step, payload) },
            after = { step, payload -> for (hook in hooks) hook.after(step, payload) },
            onError = { step, error, payload -> for (hook in hooks) hook.onError(step, error, payload) },
            observe = { work, payload ->
                if (work is Work.Observe) work.tap.observe(payload) else (work as Work.ObserveAsync).tap.observe(payload)
            },
            perform = { work, payload ->
                when (work) {
                    is Work.Nested -> work.pipeline.runAsync(payload)
                    is Work.Async -> payload.also { work.filter.call(it) }
                    else -> payload.also { (work as Work.Sync).filter.call(it) }
                }
            },
        )
    }

    // The label of the first step or Hook that can wait, also in a nested pipeline.
    private fun firstAsync(): String? {
        for (hook in hooks) if (hook is Watcher.Async) return labelOf(hook.hook)
        for (step in steps) {
            val work = step.work
            val waits = work is Work.Async || work is Work.ObserveAsync || (work is Work.Valve && work.filter is Work.Async)
            if (waits) return step.label
            if (work is Work.Nested) work.pipeline.firstAsync()?.let { return it }
        }
        return null
    }

    private inline fun recorded(state: State, run: () -> P): P {
        val ticket = runs.start()
        try {
            return run()
        } finally {
            runs.end(ticket, state)
        }
    }

    // The order of a run, for run and for runAsync: this is inline, so that in runAsync each part can wait.
    private inline fun drive(
        input: P,
        state: State,
        cancels: Boolean,
        before: (String, P) -> Unit,
        after: (String, P) -> Unit,
        onError: (String, Exception, P) -> Unit,
        observe: (Work<P>, P) -> Unit,
        perform: (Work<P>, P) -> P,
    ): P {
        var payload = input
        before("", payload)
        for (step in steps) {
            var work = step.work
            if (work is Work.Observe || work is Work.ObserveAsync) {
                try {
                    observe(work, payload)
                } catch (error: Exception) {
                    if (cancels && error is CancellationException) throw error
                    state.failures.add(StepFailure(step.label, error))
                }
                state.executedLabels.add(step.label)
                continue
            }
            val started = if (timing) TimeSource.Monotonic.markNow() else null
            // A Hook that throws in before or after fails the step, as in the other runtimes.
            try {
                before(step.label, payload)
                var ran = true
                if (work is Work.Valve) {
                    ran = work.predicate.test(payload)
                    work = work.filter
                }
                // A nested pipeline gives new data: a failure inside leaves this data as it was.
                if (ran) payload = perform(work, payload)
                (if (ran) state.executedLabels else state.skippedLabels).add(step.label)
                after(step.label, payload)
            } catch (error: Exception) {
                if (started != null) state.times[step.label] = started.elapsedNow()
                if (cancels && error is CancellationException) throw error
                // The failing step first, then the pipeline: onError fires at both levels, as before and after do.
                onError(step.label, error, payload)
                onError("", error, payload)
                throw error
            }
            if (started != null) state.times[step.label] = started.elapsedNow()
            if (lineage) (payload as? Stamped)?.stamp(step.label)
        }
        after("", payload)
        return payload
    }

    // The second use of a label in one pipeline is "AddFilter#2".
    private fun push(label: String, work: Work<P>) {
        val count = uses.merge(label, 1, Int::plus)!!
        steps.add(Step(if (count > 1) "$label#$count" else label, work))
    }
}

/** Pipeline runs steps in order on a [Payload]. */
typealias Pipeline = PipelineOf<Payload>
