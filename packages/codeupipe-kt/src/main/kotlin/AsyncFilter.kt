// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** An async Filter: it can wait. A pipeline that has one runs with runAsync. */
interface AsyncFilterOf<P> {
    suspend fun call(payload: P)
}

/** AsyncFilterOf a [Payload]. */
typealias AsyncFilter = AsyncFilterOf<Payload>
