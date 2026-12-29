<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe for Swift

codeupipe is a library for writing a program as a pipeline of small steps.
This is the Swift runtime. It has no dependencies.

It implements the same contract as the other packages:
[conformance/API.md](../../conformance/API.md), and passes its conformance
cases, sync and async (`python conformance/run.py swift:run swift:run_async`).
Its linter is [codeupipe-lint for Swift](../codeupipe-lint-swift/README.md),
and its compiler is
[codeupipe-compile for Swift](../codeupipe-compile-swift/README.md).

The version is below 1.0: the package is not stable yet, and a new version
can change in a way that is not compatible.

It needs Swift 6, on macOS 13, iOS 16, tvOS 16 or watchOS 9 and later, or on
Linux. To use it from a copy of this repository, name the package in
`Package.swift`:

```swift
dependencies: [.package(name: "codeupipe", path: "../codeupipe")],
targets: [
    .target(name: "Shop", dependencies: [.product(name: "Codeupipe", package: "codeupipe")]),
]
```

SwiftPM reads a package from the root of its repository only, so
[Package.swift](../../Package.swift) is there.

## The eight primitives

| Primitive | What it does | Who writes it |
|---|---|---|
| **Payload** | Carries the data | The library |
| **Filter** | Changes the data | You |
| **Predicate** | Asks a yes-or-no question about the data | You |
| **Valve** | Joins a Predicate to a Filter: the Filter runs when the answer is yes | The library. You add one with `addValve(predicate, filter)` |
| **Tap** | Reads the data as it goes by | You |
| **Hook** | Is called before and after each step | You |
| **State** | Records which steps ran | The library |
| **Pipeline** | Runs the steps in order | You |

## Example

[Examples/Pricing/](Examples/Pricing/) has one type in each file. The
pipeline file adds them.

```swift
// DiscountFilter.swift
struct DiscountFilter: Filter {
    let rate: Double

    func call(_ payload: inout Payload) {
        let price = payload.get("price")?.number ?? 0
        payload.insert("price", (price * (1 - rate) * 100).rounded() / 100)
    }
}
```

```swift
// AtLeastPredicate.swift
struct AtLeastPredicate: Predicate {
    let key: String
    let minimum: Double

    func test(_ payload: Payload) -> Bool {
        (payload.get(key)?.number ?? 0) >= minimum
    }
}
```

```swift
// PricingPipeline.swift
final class PricingPipeline: Pipeline, @unchecked Sendable {
    override init() {
        super.init()
        addFilter(DiscountFilter(rate: 0.1))
        // MarkBulkFilter runs only when the predicate is true.
        addValve(AtLeastPredicate(key: "qty", minimum: 10), MarkBulkFilter())
        // A Tap only reads. If it fails, State records the error and the run goes on.
        addTap(AuditTap())
    }
}
```

```swift
let result = try PricingPipeline().run(["price": 100, "qty": 12])
print(Value(result.toDict()))
// {"bulk": true, "price": 90, "qty": 12}
```

From the root of the repository: `swift run pricing-example`.

## A step that waits

Write an `AsyncFilter`, an `AsyncTap` or an `AsyncHook`: its methods are
`async`. Run the pipeline with `runAsync`:

```swift
struct LookUpRateFilter: AsyncFilter {
    func call(_ payload: inout Payload) async throws {
        payload.insert("rate", try await RateService.rate(for: payload.get("tier")?.string ?? ""))
    }
}

let result = try await PricingAsyncPipeline().runAsync(payload)
```

- `runAsync` takes sync steps too, and runs one step at a time.
- `run` refuses a pipeline that has an async step or Hook, also in a nested
  pipeline, before a step runs. It throws `AsyncStepInSyncRun`.
- A run ends when a step throws a `CancellationError`. That is not a failure
  of a step: no Hook is told, and a Tap does not record it.

[Examples/PricingAsync/](Examples/PricingAsync/) runs with
`swift run pricing-async-example`.

## Data of your own

`Payload` is the default, and it stays the default: a map of JSON-shaped
values that any developer can read, in any runtime of codeupipe.

You can opt in to a type of your own. It is a struct that is `Sendable`:

```swift
struct Order {
    var price: Double
    var qty: Double
    var bulk = false
}

struct MarkBulkFilter: FilterOf {
    func call(_ order: inout Order) { order.bulk = true }
}

let pipeline = PipelineOf<Order>()
pipeline.addValve(BulkPredicate(), MarkBulkFilter())
```

Each primitive has a generic form, `FilterOf`, `PredicateOf`, `TapOf`,
`HookOf` and `PipelineOf<Order>`. Swift finds the type of the data from the
method. `Filter` is the `FilterOf` that carries a Payload. A step for another
type does not compile. Lineage is kept only if the type is also `Stamped`.

## Names

The names are those of the contract, in camelCase.

| Contract | Swift |
|---|---|
| `add_filter`, `add_valve`, `add_tap`, `add_pipeline`, `use_hook` | `addFilter`, `addValve`, `addTap`, `addPipeline`, `useHook`. Each takes the sync and the async form |
| `run(p)`, `run(p, state)`, `run_async` | `run(p)`, `run(p, state: &state)`, `runAsync(p)`, `runAsync(p, state: &state)` |
| `state`, `labels` | The same |
| `observe(timing, lineage)` | `observe(timing: true, lineage: false)` |
| `get`, `has`, `insert`, `remove`, `merge`, `copy` | The same |
| `to_dict`, `with_trace`, `trace_id`, `lineage` | `toDict`, `withTrace`, `traceId`, `lineage` |
| Hook: `before`, `after`, `on_error` | `before`, `after`, `onError` |
| A named pipeline: `class PricingPipeline(Pipeline)` | A final class that inherits `Pipeline` and adds its steps in its `init` |

## Differences from the other languages

- **A value is a `Value`**: null, a Bool, a number, a string, a list or a map.
  A literal is one. Read it with `.number`, `.string`, `.bool`, `.list` or
  `.map`, which give nil for a value of another type.
- **A number is a `Double`.** JSON has one number type, so `insert("qty", 12)`
  keeps `12.0`.
- **`get(key)` gives nil when a key is absent.** A null value is `Value.null`,
  and not nil. `get(key, fallback)` gives the fallback for an absent key only.
- **A Payload is a struct.** An assignment makes a copy, so the input of the
  caller is not changed, and a Tap, a Predicate and a Hook cannot write to it:
  that does not compile.
- **What the contract refuses when a step is added is a compile error.** A
  closure is not a Filter, and `addValve(filter, predicate)` does not compile.
- **A Pipeline can be run from many tasks at the same time**, and each run
  writes into a State of its own. Add the steps before the first run. `state`
  is the State of the run that started last, once it has ended. A caller with
  more than one run at a time gives each its own: `run(input, state: &state)`.
- **A class that inherits `Pipeline` needs `@unchecked Sendable`.** Swift asks
  for it on each subclass. Give such a class no variables of its own.
- **Foundation has a `Predicate` too.** In a file that imports Foundation,
  write `Codeupipe.Predicate`.
- **The keys have no order**, as in a `Dictionary`.
- **The label** is the name of the step's type, without its module and its type
  arguments.

## Development

From the root of the repository:

```bash
swift test --filter CodeupipeTests
```

One primitive is in each file.

## License

Apache License 2.0.
