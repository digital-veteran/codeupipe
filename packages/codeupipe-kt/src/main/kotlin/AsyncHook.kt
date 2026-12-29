// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/**
 * An async Hook: it can wait. The run waits for it.
 *
 * The step is the label of the step, or "" for the pipeline itself. An exception that a Hook throws stops the run.
 */
interface AsyncHookOf<P> {
    suspend fun before(step: String, payload: P) {}

    suspend fun after(step: String, payload: P) {}

    /** For a failure, it is told for the step first, and then for the pipeline. */
    suspend fun onError(step: String, error: Exception, payload: P) {}
}

/** AsyncHookOf a [Payload]. */
typealias AsyncHook = AsyncHookOf<Payload>
