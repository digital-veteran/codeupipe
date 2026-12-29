// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricing

import codeupipe.Filter
import codeupipe.Payload

/** Takes a rate off the price. */
class DiscountFilter(private val rate: Double) : Filter {
    override fun call(payload: Payload) {
        val price = payload.get("price") as? Double ?: 0.0
        payload.insert("price", Math.round(price * (1 - rate) * 100) / 100.0)
    }
}
