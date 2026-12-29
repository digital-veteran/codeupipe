// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** An async Tap: it can wait. The run waits for it. */
interface AsyncTapOf<P> {
    suspend fun observe(payload: P)
}

/** AsyncTapOf a [Payload]. */
typealias AsyncTap = AsyncTapOf<Payload>
