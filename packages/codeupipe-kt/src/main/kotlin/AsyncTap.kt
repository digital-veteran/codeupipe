package codeupipe

/** An async Tap: it can wait. The run waits for it. */
interface AsyncTapOf<P> {
    suspend fun observe(payload: P)
}

/** AsyncTapOf a [Payload]. */
typealias AsyncTap = AsyncTapOf<Payload>
