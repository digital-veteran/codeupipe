<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe for Kotlin

codeupipe is a library for writing a program as a pipeline of small steps.
This is the Kotlin runtime, for the JVM. Its only dependency is the standard
library of Kotlin.

It implements the same contract as the other packages:
[conformance/API.md](../../conformance/API.md), and passes its conformance
cases, sync and async (`python conformance/run.py kotlin:run kotlin:run_async`).
Its linter is [codeupipe-lint for Kotlin](../codeupipe-lint-kt/README.md), and
its compiler is [codeupipe-compile for Kotlin](../codeupipe-compile-kt/README.md).

The version is below 1.0: the package is not stable yet, and a new version
can change in a way that is not compatible.

It needs Java 17 or later, and is built with Kotlin 2.2. It is not on Maven
Central yet. To use it from a copy of this repository, name the build in
`settings.gradle.kts`:

```kotlin
includeBuild("../codeupipe")
```

and the package in `build.gradle.kts`:

```kotlin
dependencies { implementation("codeupipe:codeupipe-kt") }
```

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

[examples/pricing/](examples/pricing/) has one class in each file. The
pipeline file adds them.

```kotlin
// DiscountFilter.kt
class DiscountFilter(private val rate: Double) : Filter {
    override fun call(payload: Payload) {
        val price = payload.get("price") as? Double ?: 0.0
        payload.insert("price", Math.round(price * (1 - rate) * 100) / 100.0)
    }
}
```

```kotlin
// AtLeastPredicate.kt
class AtLeastPredicate(private val key: String, private val minimum: Double) : Predicate {
    override fun test(payload: Payload): Boolean = (payload.get(key) as? Double ?: 0.0) >= minimum
}
```

```kotlin
// PricingPipeline.kt
class PricingPipeline : Pipeline() {
    init {
        addFilter(DiscountFilter(0.1))
        // MarkBulkFilter runs only when the predicate is true.
        addValve(AtLeastPredicate("qty", 10.0), MarkBulkFilter())
        // A Tap only reads. If it fails, State records the error and the run goes on.
        addTap(AuditTap())
    }
}
```

```kotlin
val result = PricingPipeline().run(Payload("price" to 100, "qty" to 12))
println(result.toDict().toSortedMap())
// {bulk=true, price=90.0, qty=12.0}
```

From the root of the repository: `gradle :codeupipe-kt:pricing`.

## A step that waits

Write an `AsyncFilter`, an `AsyncTap` or an `AsyncHook`: its methods are
`suspend` functions. Run the pipeline with `runAsync`, in a coroutine:

```kotlin
class LookUpRateFilter : AsyncFilter {
    override suspend fun call(payload: Payload) {
        payload.insert("rate", RateService.rateFor(payload.get("tier") as? String ?: ""))
    }
}

val result = PricingAsyncPipeline().runAsync(payload)
```

- `runAsync` takes sync steps too, and runs one step at a time.
- `run` refuses a pipeline that has an async step or Hook, also in a nested
  pipeline, before a step runs.
- `runAsync` starts no thread and needs no library: it works in the coroutines
  of `kotlinx.coroutines`, and in each other kind.
- A run whose coroutine is cancelled ends. That is not a failure of a step: no
  Hook is told, and a Tap does not record it.
- `withTimeout` of `kotlinx.coroutines` throws a `CancellationException` too, so
  a step that lets it out ends the run in that way. To make it a failure of the
  step, use `withTimeoutOrNull` and throw an exception of your own.

[examples/pricingasync/](examples/pricingasync/) runs with
`gradle :codeupipe-kt:pricingAsync`.

## A payload of your own

`Payload` is the default, and it stays the default: a map of JSON-shaped
values that any developer can read, in any runtime of codeupipe.

You can opt in to a type of your own. It implements `PipelineData`, which has
one method, `copy()`:

```kotlin
class Order(var price: Double, var qty: Double, var bulk: Boolean = false) : PipelineData<Order> {
    override fun copy() = Order(price, qty, bulk)
}

class MarkBulkFilter : FilterOf<Order> {
    override fun call(payload: Order) {
        payload.bulk = true
    }
}

val pipeline = PipelineOf<Order>()
pipeline.addValve(BulkPredicate(), MarkBulkFilter())
```

Each primitive has a generic form, `FilterOf<P>`, `PredicateOf<P>`, `TapOf<P>`,
`HookOf<P>` and `PipelineOf<P>`, and a short name for the Payload: `Filter` is
`FilterOf<Payload>`, the same type. A step for another type does not compile.
Lineage is kept only if the type also implements `Stamped`.

## Names

The names are those of the contract, in camelCase.

| Contract | Kotlin |
|---|---|
| `add_filter`, `add_valve`, `add_tap`, `add_pipeline`, `use_hook` | `addFilter`, `addValve`, `addTap`, `addPipeline`, `useHook`. Each takes the sync and the async form |
| `run(p)`, `run(p, state)`, `run_async` | `run(p)`, `run(p, state)`, `runAsync(p)`, `runAsync(p, state)` |
| `state`, `labels` | The same |
| `observe(timing, lineage)` | `observe(timing = true, lineage = false)` |
| `get`, `has`, `insert`, `remove`, `merge`, `copy` | The same |
| `to_dict`, `with_trace`, `trace_id`, `lineage` | `toDict`, `withTrace`, `traceId`, `lineage` |
| Hook: `before`, `after`, `on_error` | `before`, `after`, `onError` |
| A named pipeline: `class PricingPipeline(Pipeline)` | A class that extends `Pipeline()` and adds its steps in an `init` block |

## Differences from the other languages

- **A number is a `Double`.** JSON has one number type, so `insert("qty", 12)`
  keeps `12.0`, also in a list and in a map. Read it with `as? Double`. An
  `as? Int` gives null each time.
- **`get(key)` gives null when a key is absent**, and for a null value. `has`
  tells the two apart, and `get(key, default)` gives the default for an absent
  key only.
- **A Filter changes the Payload in place**, and gives nothing back. A run
  works on a copy, so the input of the caller is not changed.
- **A Tap, a Predicate and a Hook can write to the Payload**: the type does not
  stop them. The linter does (CUP-I004).
- **What the contract refuses when a step is added is a compile error.** A
  lambda is not a Filter, and `addValve(filter, predicate)` does not compile.
- **A Pipeline can be run from many threads at the same time**, and each run
  writes into a State of its own. Add the steps before the first run. `state`
  is the State of the run that started last, once it has ended. A caller with
  runs in many threads gives each its own: `run(input, State())`.
- **A failure is an `Exception`**, and `run` throws that same exception. An
  `Error`, such as an `OutOfMemoryError`, is a failure of the program and not
  of a step: it is not caught.
- **The keys have no order**, as in a `HashMap`.
- **The label** is the name of the step's class, without its package. An object
  expression gives `anonymous`.
- It is for the JVM (and so for Android). Kotlin/Native and Kotlin/JS are not
  built.

## Development

The Kotlin packages are one Gradle build. From the root of the repository:

```bash
gradle :codeupipe-kt:test
```

One primitive is in each file.

## License

Apache License 2.0.
