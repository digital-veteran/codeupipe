package codeupipe

/** An async Filter: it can wait. A pipeline that has one runs with runAsync. */
interface AsyncFilterOf<P> {
    suspend fun call(payload: P)
}

/** AsyncFilterOf a [Payload]. */
typealias AsyncFilter = AsyncFilterOf<Payload>
