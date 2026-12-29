// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** A Filter changes the data. It gets the data of the run, and writes into it.
 *
 *     class DiscountFilter(private val rate: Double) : Filter {
 *         override fun call(payload: Payload) {
 *             val price = payload.get("price") as? Double ?: 0.0
 *             payload.insert("price", price * (1 - rate))
 *         }
 *     }
 *
 * An exception that it throws stops the run. */
interface FilterOf<P> {
    fun call(payload: P)
}

/** FilterOf a [Payload]. */
typealias Filter = FilterOf<Payload>
