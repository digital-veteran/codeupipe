// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** Keeps the State of the run of a pipeline that started last. */
internal class Runs {
    private var started = 0L
    private var last = State()

    @Synchronized
    fun start(): Long = ++started

    /** A run that started later (in this run, or in another thread) has the State of the pipeline. */
    @Synchronized
    fun end(ticket: Long, state: State) {
        if (ticket == started) last = state
    }

    @Synchronized
    fun last(): State = last
}
