// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricingasync

import codeupipe.AsyncFilter
import codeupipe.Payload

/** Asks the rate service for the rate of the customer, and waits for it. */
class LookUpRateFilter : AsyncFilter {
    override suspend fun call(payload: Payload) {
        payload.insert("rate", RateService.rateFor(payload.get("tier") as? String ?: ""))
    }
}
