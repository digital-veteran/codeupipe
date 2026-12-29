// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricingasync

import codeupipe.Pipeline
import pricing.AuditTap

/** The price of an order, with a rate that another service gives. */
class PricingAsyncPipeline : Pipeline() {
    init {
        addFilter(LookUpRateFilter())
        addFilter(ApplyRateFilter())
        addTap(AuditTap())
    }
}
