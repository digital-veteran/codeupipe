<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# Swift

The packages are [codeupipe-swift](../../packages/codeupipe-swift/README.md),
[codeupipe-lint-swift](../../packages/codeupipe-lint-swift/README.md),
[codeupipe-compile-swift](../../packages/codeupipe-compile-swift/README.md) and
[codeupipe-add-swift](../../packages/codeupipe-add-swift/README.md). They need
Swift 6. The first three are one SwiftPM package at the root of the repository,
with no dependencies. The last is a package of its own, because it needs Yams.

## The runtime ([API.md](../API.md), "Runtimes")

| | Swift |
|---|---|
| Package | `packages/codeupipe-swift`: the module `Codeupipe`, for Linux and for the systems of Apple |
| Names | camelCase, as TypeScript |
| Run | `run(p)` is sync, `runAsync(p)` is `async`. Each takes the caller's State too, as `state: &state` |
| Absent | `get` gives nil for an absent key, and `Value.null` for a null value |
| Label of a step | The name of the step's type, without its module |
| Compile | `packages/codeupipe-compile-swift`: a struct with one property for each key |
| Linter | `packages/codeupipe-lint-swift` |
| A type of your own | A `Sendable` struct, then `PipelineOf<Order>`, and steps that are a `FilterOf` |

- **Sync and async in one Pipeline.** `AsyncFilter`, `AsyncTap` and
  `AsyncHook` have `async` methods. `run` refuses them before a step runs. A
  Predicate is sync, as in Rust.
- **Refused when added, at compile time.** A step has the type of its role, so
  a closure is not a step and the arguments of `addValve` are in one order
  only. A Tap, a Predicate and a Hook cannot write to the Payload.
- **Numbers.** A value is null, a Bool, a Double, a String, a list or a map. An
  Int becomes a Double.
- **A failure is an Error that a step throws.** A trap, such as an index out of
  range, ends the program, as it does in all Swift code. A `CancellationError`
  ends an async run and is not a failure of a step.

## The targets

| Target | How it runs |
|---|---|
| `swift:run` | `run` of the runtime. SwiftPM builds the runner |
| `swift:run_async` | `runAsync`, with async steps and sync steps in turn |
| `swift:static` | `codeupipe-compile` for Swift: each case is written as Swift with a type for each step, compiled, and run as plain code. It shows State and Hooks through `runObserved` |

With no arguments, `run.py` leaves them out when the machine has no `swift`.

- **swift:run**: 44 pass, 0 fail, 20 unsupported
- **swift:run_async**: 49 pass, 0 fail, 15 unsupported
- **swift:static**: 48 pass, 0 fail, 16 unsupported

These are the numbers of Rust. The cases that they do not play are those that
need the other kind of run, those with an async Predicate or an awaited
function as a step, and, for compiled code, the one that asks a Pipeline
object for its last State.

## `codeupipe add` ([ADD.md](../ADD.md))

`swift:add` passes the 47 cases.

| | Swift |
|---|---|
| Component | `<dir>/DiscountFilter.swift`. The default `dir` is that of the first target of `Package.swift` |
| Test | `Tests/<Module>Tests/DiscountFilterTests.swift`, with XCTest |
| Import | The module: the target of `Package.swift` that has the directory |
| Filter | `struct DiscountFilter: Filter` with `func call(_ payload: inout Payload)` |
| Pipeline | `final class PricingPipeline: Pipeline, @unchecked Sendable`, which adds its steps in its `init` |
| Step in a layout | `addFilter(DiscountFilter())` |
| Nested pipeline in a layout | `addPipeline(CleanPipeline())` |
| Layout reader | `Yams`, from GitHub |
