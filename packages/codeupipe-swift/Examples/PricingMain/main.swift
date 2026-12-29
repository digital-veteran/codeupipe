// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Pricing

// Runs the pipeline with a Hook and shows its State.
let pipeline = PricingPipeline()
pipeline.useHook(PrintStepsHook())

print("steps:")
let result = try pipeline.run(["price": 100, "qty": 12])

print("result:   \(Value(result.toDict()))")
print("executed: \(pipeline.state.executed)")
print("skipped:  \(pipeline.state.skipped)")
