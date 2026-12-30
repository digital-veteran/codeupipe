package codeupipe

/** A Tap reads the data as it goes by. An exception that it throws is kept in [State], and the run goes on. */
interface TapOf<P> {
    fun observe(payload: P)
}

/** TapOf a [Payload]. */
typealias Tap = TapOf<Payload>
