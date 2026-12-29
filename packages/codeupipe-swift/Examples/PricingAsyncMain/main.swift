// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import PricingAsync

// A pipeline with an async step runs with runAsync.
let result = try await PricingAsyncPipeline().runAsync(["price": 100, "qty": 12, "tier": "gold"])
print("result:   \(Value(result.toDict()))")
