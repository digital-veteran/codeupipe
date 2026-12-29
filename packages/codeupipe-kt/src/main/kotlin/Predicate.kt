// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** A Predicate asks a yes-or-no question about the data. It reads the data, and does not write it. */
interface PredicateOf<P> {
    fun test(payload: P): Boolean
}

/** PredicateOf a [Payload]. */
typealias Predicate = PredicateOf<Payload>
