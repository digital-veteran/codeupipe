// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// The price of an order.
public final class PricingPipeline: Pipeline, @unchecked Sendable {
    public override init() {
        super.init()
        addFilter(DiscountFilter(rate: 0.1))
        // MarkBulkFilter runs only when the predicate is true.
        addValve(AtLeastPredicate(key: "qty", minimum: 10), MarkBulkFilter())
        // A Tap only reads. If it fails, State records the error and the run goes on.
        addTap(AuditTap())
    }
}
