// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** The data of a pipeline. A type of your own can take the place of [Payload] when it can give a copy of itself. */
interface PipelineData<P> {
    /** A value of its own, with the same contents. A run works on a copy of its input. */
    fun copy(): P
}
