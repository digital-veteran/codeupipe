# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""The pricing example in Swift, and the one with an async step, live and compiled, for examples.py."""

_DRIVER = """let result = try Pricing.run(PricingData(price: {price}, qty: {qty}))
let fields: [String: Pricing.Value?] = [
    "price": result.price.map {{ .number($0) }}, "qty": result.qty.map {{ .number($0) }}, "bulk": result.bulk.map {{ .bool($0) }},
]
print("result:   \\(Pricing.Value.map(fields.compactMapValues {{ $0 }}))")
"""
_ASYNC_DRIVER = """// No step names the key "qty".
let input = PricingData(tier: "gold", price: {price}, cupOther: ["qty": {qty}])
let result = try await Pricing.runAsync(input)
let fields: [String: Pricing.Value?] = [
    "price": result.price.map {{ .number($0) }}, "rate": result.rate.map {{ .number($0) }}, "tier": result.tier.map {{ .string($0) }},
]
print("result:   \\(Pricing.Value.map(result.cupOther.merging(fields.compactMapValues {{ $0 }}) {{ $1 }}))")
"""
_PACKAGE = """// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "cupexample", platforms: [.macOS(.v13)],
    targets: [.executableTarget(name: "cupexample", path: "Sources")])
"""


def languages(tools):
    def compiled(work, sources, pipeline, main):
        """What the compiled form prints. ``main`` is the file that runs it."""
        tools.write(work / "Package.swift", _PACKAGE)
        tools.write(work / "Sources/main.swift", main)
        examples = tools.REPO / "packages/codeupipe-swift/Examples"
        tools.output(["swift", "run", "--package-path", tools.REPO, "codeupipe-compile", *(examples / name for name in sources),
                      pipeline, "--name", "Pricing", "--out", work / "Sources/Pricing.swift"])
        return tools.output(["swift", "run", "--package-path", work, "cupexample"])

    def swift(work):
        live = tools.output(["swift", "run", "--package-path", tools.REPO, "pricing-example"])
        main = _DRIVER.format(price=tools.PRICE, qty=tools.QTY)
        return live, compiled(work, ["Pricing"], "PricingPipeline", main)

    def swift_async(work):
        live = tools.output(["swift", "run", "--package-path", tools.REPO, "pricing-async-example"])
        main = _ASYNC_DRIVER.format(price=tools.PRICE, qty=tools.QTY)
        return live, compiled(work, ["Pricing", "PricingAsync"], "PricingAsyncPipeline", main)

    return {"swift": swift, "swift-async": swift_async}
