import Codeupipe
import Pricing

/// The price of an order, with a rate that another service gives.
public final class PricingAsyncPipeline: Pipeline, @unchecked Sendable {
    public override init() {
        super.init()
        addFilter(LookUpRateFilter())
        addFilter(ApplyRateFilter())
        addTap(AuditTap())
    }
}
