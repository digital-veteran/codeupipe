// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.Filter
import codeupipe.Hook
import codeupipe.Payload
import codeupipe.Predicate
import codeupipe.State
import codeupipe.Tap
import cupops.AwaitedFilter
import cupops.AwaitedHook
import cupops.AwaitedTap
import cupops.NestedPipeline
import cupops.await

/**
 * Where the steps of a case go, so that one builder and one report serve run and run_async.
 *
 * With mixed, the steps are async and sync in turn, the first one async, so that the cases cover both and their mix.
 */
class Target(private val mixed: Boolean) {
    val pipeline = NestedPipeline()
    private var added = 0

    private fun nextWaits(): Boolean = mixed && added++ % 2 == 0

    // cup: allow-plain an edge of the runner: it adds the steps of a case
    fun filter(filter: Filter, waits: Boolean) {
        if (waits || nextWaits()) pipeline.addFilter(AwaitedFilter(filter)) else pipeline.addFilter(filter)
    }

    // cup: allow-plain an edge of the runner: it adds the steps of a case
    fun valve(predicate: Predicate, filter: Filter) {
        if (nextWaits()) pipeline.addValve(predicate, AwaitedFilter(filter)) else pipeline.addValve(predicate, filter)
    }

    // cup: allow-plain an edge of the runner: it adds the steps of a case
    fun tap(tap: Tap) {
        if (nextWaits()) pipeline.addTap(AwaitedTap(tap)) else pipeline.addTap(tap)
    }

    // cup: allow-plain an edge of the runner: it adds the steps of a case
    fun hook(hook: Hook, waits: Boolean) {
        if (waits) pipeline.useHook(AwaitedHook(hook)) else pipeline.useHook(hook)
    }

    fun inner(): Target = Target(mixed)

    // cup: allow-plain an edge of the runner: with no state, the run makes one
    fun run(input: Payload, state: State?): Payload = when {
        mixed && state != null -> await { pipeline.runAsync(input, state) }
        mixed -> await { pipeline.runAsync(input) }
        state != null -> pipeline.run(input, state)
        else -> pipeline.run(input)
    }
}
