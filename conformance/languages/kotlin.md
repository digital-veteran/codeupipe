<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# Kotlin

The packages are [codeupipe-kt](../../packages/codeupipe-kt/README.md),
[codeupipe-lint-kt](../../packages/codeupipe-lint-kt/README.md),
[codeupipe-compile-kt](../../packages/codeupipe-compile-kt/README.md) and
[codeupipe-add-kt](../../packages/codeupipe-add-kt/README.md). They need Java
17 and Gradle 8, and they are one Gradle build at the root of the repository.

## The runtime ([API.md](../API.md), "Runtimes")

| | Kotlin |
|---|---|
| Package | `packages/codeupipe-kt`: for the JVM, in the package `codeupipe` |
| Names | camelCase, as TypeScript |
| Run | `run(p)` is sync, `runAsync(p)` is a `suspend` function. Each takes the caller's State too |
| Absent | `get` gives null, for an absent key and for a null value; `has` tells them apart |
| Label of a step | The name of the step's class, without its package |
| Compile | `packages/codeupipe-compile-kt`: a data class with one property for each key |
| Linter | `packages/codeupipe-lint-kt` |
| A type of your own | A type with `PipelineData<Order>`, then `PipelineOf<Order>`, `FilterOf<Order>` |

- **Sync and async in one Pipeline.** `AsyncFilter`, `AsyncTap` and
  `AsyncHook` have `suspend` methods. `run` refuses them before a step runs.
  A Predicate is sync, as in Rust.
- **Refused when added, at compile time.** A step has the type of its role, so
  a lambda is not a step and the arguments of `addValve` are in one order only.
- **Numbers.** A value is null, a Boolean, a Double, a String, a List or a
  Map. A number of another type becomes a Double.
- **A failure is an Exception.** An `Error` of the JVM is not caught. The
  cancel of a coroutine ends the run and is not a failure of a step.

## The targets

| Target | How it runs |
|---|---|
| `kotlin:run` | `run` of the runtime. Gradle builds the runner |
| `kotlin:run_async` | `runAsync`, with async steps and sync steps in turn |
| `kotlin:static` | `codeupipe-compile` for Kotlin: each case is written as Kotlin with a class for each step, compiled, and run as plain code. It shows State and Hooks through `runObserved` |

The first build downloads the Kotlin plugin of Gradle. After that, a target
runs offline. With no arguments, `run.py` leaves them out when the machine has
no `gradle` or `java`.

- **kotlin:run**: 44 pass, 0 fail, 20 unsupported
- **kotlin:run_async**: 49 pass, 0 fail, 15 unsupported
- **kotlin:static**: 48 pass, 0 fail, 16 unsupported

These are the numbers of Rust. The cases that they do not play are those that
need the other kind of run, those with an async Predicate or an awaited
function as a step, and, for compiled code, the one that asks a Pipeline
object for its last State.

## `codeupipe add` ([ADD.md](../ADD.md))

`kotlin:add` passes the 47 cases.

| | Kotlin |
|---|---|
| Component | `<dir>/DiscountFilter.kt`. The default `dir` is `src/main/kotlin` |
| Test | `src/test/kotlin/<package>/DiscountFilterTest.kt`, with `kotlin.test` |
| Import | The package: the path after `src/main/kotlin/`, or after `src/` |
| Filter | `class DiscountFilter : Filter` with `override fun call(payload: Payload)` |
| Pipeline | `class PricingPipeline : Pipeline()`, which adds its steps in an `init` block |
| Step in a layout | `addFilter(DiscountFilter())` |
| Nested pipeline in a layout | `addPipeline(CleanPipeline())` |
| Layout reader | `snakeyaml`, from Maven Central |
