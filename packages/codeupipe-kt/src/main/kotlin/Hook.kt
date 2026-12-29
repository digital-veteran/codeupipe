// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/**
 * A Hook sees the lifecycle of a run. Write the methods that you need: each one does nothing by default.
 *
 * The step is the label of the step, or "" for the pipeline itself. An exception that a Hook throws stops the run.
 */
interface HookOf<P> {
    fun before(step: String, payload: P) {}

    fun after(step: String, payload: P) {}

    /** For a failure, it is told for the step first, and then for the pipeline. */
    fun onError(step: String, error: Exception, payload: P) {}
}

/** HookOf a [Payload]. */
typealias Hook = HookOf<Payload>
