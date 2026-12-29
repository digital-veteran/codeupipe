// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricing

import codeupipe.Pipeline

/** The price of an order. */
class PricingPipeline : Pipeline() {
    init {
        addFilter(DiscountFilter(0.1))
        // MarkBulkFilter runs only when the predicate is true.
        addValve(AtLeastPredicate("qty", 10.0), MarkBulkFilter())
        // A Tap only reads. If it fails, State records the error and the run goes on.
        addTap(AuditTap())
    }
}
