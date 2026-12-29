// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

/** The parts of a module that are the same for each pipeline. {Data} is the name of the data. "suspend " is there when the pipeline waits. */
object Support {
    val ABSENT = """
        |/** The value of a key that is absent. A key can have the value null, too. */
        |object Absent {
        |    override fun toString(): String = "Absent"
        |}
        |""".trimMargin()

    val GET = """
        |/** The value of a key, or null when it is absent, as get of a Payload gives it. */
        |private fun cupGet(field: Any?, default: Any? = null): Any? = if (field === Absent) default else field
        |""".trimMargin()

    val VALUE = """
        |/** A value as a Payload keeps it: a number is a Double, also in a list and in a map. */
        |private fun cupValue(value: Any?): Any? = when (value) {
        |    is Double, is String, is Boolean, null -> value
        |    is Number -> value.toDouble()
        |    is List<*> -> if (value.all { it === cupValue(it) }) value else value.map(::cupValue)
        |    is Map<*, *> -> if (value.values.all { it === cupValue(it) }) value else value.mapValues { cupValue(it.value) }
        |    else -> value
        |}
        |""".trimMargin()

    private val STATE = """
        |/** A Tap error that State keeps. */
        |class StepFailure(val label: String, val error: Exception)
        |
        |/** What happened in one run of runObserved. A run empties it first. */
        |class State(
        |    /** Have the time of each step, in timings. */
        |    val timing: Boolean = false,
        |) {
        |    val executed = ArrayList<String>()
        |    val skipped = ArrayList<String>()
        |    val errors = ArrayList<StepFailure>()
        |    val timings = LinkedHashMap<String, Duration>()
        |}
        |
        |/** Sees the lifecycle of a run, as a Hook does. step is "" for the pipeline itself. */
        |interface Observer {
        |    suspend fun before(step: String, payload: {Data}) {}
        |
        |    suspend fun after(step: String, payload: {Data}) {}
        |
        |    suspend fun onError(step: String, error: Exception, payload: {Data}) {}
        |}
        |
        |/** Tells the State and the observers of each step. */
        |private class CupWatch(private val state: State, private val observers: List<Observer>) {
        |    suspend fun start(payload: {Data}) {
        |        listOf(state.executed, state.skipped, state.errors).forEach { it.clear() }
        |        state.timings.clear()
        |        for (one in observers) one.before("", payload)
        |    }
        |
        |    suspend fun end(payload: {Data}) {
        |        for (one in observers) one.after("", payload)
        |    }
        |
        |    suspend inline fun tap(label: String, work: () -> Unit) {
        |        try {
        |            work()
        |{cancelled}        } catch (error: Exception) {
        |            state.errors.add(StepFailure(label, error))
        |        }
        |        state.executed.add(label)
        |    }
        |
        |    /** work gives the data after the step, or null for a step that is skipped. */
        |    suspend inline fun step(label: String, payload: {Data}, work: ({Data}) -> {Data}?): {Data} {
        |        val started = TimeSource.Monotonic.markNow()
        |        for (one in observers) one.before(label, payload)
        |        val out = try {
        |            work(payload)
        |{cancelled}        } catch (error: Exception) {
        |            if (state.timing) state.timings[label] = started.elapsedNow()
        |            for (one in observers) one.onError(label, error, payload)
        |            for (one in observers) one.onError("", error, payload)
        |            throw error
        |        }
        |        (if (out == null) state.skipped else state.executed).add(label)
        |        for (one in observers) one.after(label, out ?: payload)
        |        if (state.timing) state.timings[label] = started.elapsedNow()
        |        return out ?: payload
        |    }
        |}
        |""".trimMargin()

    // The run ends when its coroutine is cancelled: that is not a failure of a step.
    private const val CANCELLED = "        } catch (error: CancellationException) {\n            throw error\n"

    // cup: allow-plain part of EmitModuleFilter: the text of the module
    fun state(data: String, waits: Boolean): String {
        val text = STATE.replace("{Data}", data).replace("{cancelled}", if (waits) CANCELLED else "")
        return if (waits) text else text.replace("suspend ", "")
    }
}
