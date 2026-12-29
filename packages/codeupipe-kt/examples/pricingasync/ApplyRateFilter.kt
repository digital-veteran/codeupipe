// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricingasync

import codeupipe.Filter
import codeupipe.Payload

/** Takes the rate off the price. */
class ApplyRateFilter : Filter {
    override fun call(payload: Payload) {
        val price = payload.get("price") as? Double ?: 0.0
        val rate = payload.get("rate") as? Double ?: 0.0
        payload.insert("price", Math.round(price * (1 - rate) * 100) / 100.0)
    }
}
