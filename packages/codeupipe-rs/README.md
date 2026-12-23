<!-- Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe. -->
# codeupipe for Rust

codeupipe is a library for writing a program as a pipeline of small steps.
This is the Rust runtime. It has no dependencies.

It implements the same contract as the Python and TypeScript packages:
[conformance/API.md](../../conformance/API.md), and passes all its
conformance cases (`python conformance/run.py rust:run`). The linter for
Rust is [packages/codeupipe-lint-rs/](../codeupipe-lint-rs/), and the
compiler is [packages/codeupipe-compile-rs/](../codeupipe-compile-rs/).

The version is below 1.0: the package is not stable yet, and a new version
can change in a way that is not compatible.

The crate is not on crates.io yet. Use it from this repository:

```toml
[dependencies]
codeupipe = { git = "https://github.com/digital-veteran/codeupipe", branch = "dev" }
```

## The eight primitives

| Primitive | What it does | Who writes it |
|---|---|---|
| **Payload** | Carries the data | The library |
| **Filter** | Changes the data | You |
| **Predicate** | Asks a yes-or-no question about the data | You |
| **Valve** | Joins a Predicate to a Filter: the Filter runs when the answer is yes | The library. You add one with `add_valve(predicate, filter)` |
| **Tap** | Reads the data as it goes by | You |
| **Hook** | Is called before and after each step | You |
| **State** | Records which steps ran | The library |
| **Pipeline** | Runs the steps in order | You |

## Example

[examples/pricing/](examples/pricing/) has one type in each file. The
pipeline file adds them.

```rust
// discount_filter.rs
use codeupipe::{Filter, Payload, StepError, Value};

pub struct DiscountFilter {
    rate: f64,
}

impl Filter for DiscountFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let price = payload.get("price").and_then(Value::as_f64).unwrap_or(0.0) * (1.0 - self.rate);
        payload.insert("price", (price * 100.0).round() / 100.0);
        Ok(())
    }
}
```

```rust
// at_least_predicate.rs
use codeupipe::{Payload, Predicate, Value};

pub struct AtLeastPredicate {
    key: String,
    minimum: f64,
}

impl Predicate for AtLeastPredicate {
    fn test(&self, payload: &Payload) -> bool {
        payload.get(&self.key).and_then(Value::as_f64).unwrap_or(0.0) >= self.minimum
    }
}
```

```rust
// pricing_pipeline.rs
use codeupipe::{NamedPipeline, Pipeline};

pub struct PricingPipeline;

impl NamedPipeline for PricingPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(DiscountFilter::new(0.1));
        // MarkBulkFilter runs only when the predicate is true.
        pipeline.add_valve(AtLeastPredicate::new("qty", 10.0), MarkBulkFilter);
        // A Tap only reads. If it fails, State records the error and the run goes on.
        pipeline.add_tap(AuditTap);
    }
}
```

```rust
use codeupipe::{Map, Payload, Pipeline};

let pipeline = Pipeline::named(PricingPipeline);
let result = pipeline.run(&Payload::from_map(Map::from([("price", 100.0), ("qty", 12.0)])))?;
result.to_dict();
// {"price": 90, "qty": 12, "bulk": true}
```

```bash
cargo run --example pricing
```

## Step contracts

A pipeline can say what its input must have, and a step what it needs and
promises. Each run checks it:

```rust
use codeupipe::{Conditions, KeyPredicate, KeyType, NamedPipeline, Pipeline};

pub struct CheckedPricingPipeline;

impl NamedPipeline for CheckedPricingPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_pipeline(Pipeline::named(PricingPipeline));
    }

    fn requires(&self) -> Conditions {
        vec![
            Box::new(KeyPredicate::new("price", KeyType::Number)),
            Box::new(KeyPredicate::new("qty", KeyType::Number)),
        ]
    }
}

let error = Pipeline::named(CheckedPricingPipeline).run(&Payload::new()).unwrap_err();
// CheckedPricingPipeline requires KeyPredicate(price, number)
```

- **`requires`** is asked before the step, and **`ensures`** after it. Both are methods
  of `Filter`, `AsyncFilter` and `NamedPipeline`, and give a list of Predicates,
  `KeyPredicate` or your own. A step that has neither has no conditions.
- **`Tap` and `AsyncTap`** have `requires` only. A false one is a Tap failure: it is
  recorded, and the run goes on.
- **Put them where data comes in:** `requires` on the pipeline, and `ensures` on a
  step that loads data
  ([why](../../docs/contracts-plan.md#where-to-put-one)).
- **A condition about a setting** reads it: `KeyPredicate::new(&self.key, None)`. With
  `None` the key is only there, also with a null value.
- **The error** is a `StepContractError` in the `StepError`:
  `error.downcast_ref::<StepContractError>()`. It never has the value.
- **A misspelled `require`** in `impl Filter` does not compile. In an `impl` block of the
  type itself it is a method like any other, and no run checks it.

The rules are in [conformance/API.md](../../conformance/API.md), "Step
contracts". Compiled code makes the same checks.

## A payload of your own

`Payload` is the default, and it stays the default: a map of JSON-shaped
values that any developer can read, in any runtime of codeupipe. It shows
that anything can go there.

You can opt in to a type of your own, such as the struct that you would
write anyway. Implement `PipelineData` for it (one line), and the steps of
that pipeline take the struct:

```rust
#[derive(Clone)]
pub struct Order {
    pub price: f64,
    pub qty: u32,
    pub bulk: bool,
}

impl PipelineData for Order {}

impl Filter<Order> for MarkBulkFilter {
    fn call(&self, order: &mut Order) -> Result<(), StepError> {
        order.bulk = true;
        Ok(())
    }
}

impl NamedPipeline<Order> for PricingPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline<Order>) {
        pipeline.add_filter(DiscountFilter::new(0.1));
        pipeline.add_valve(AtLeastPredicate::new(10), MarkBulkFilter);
        pipeline.add_tap(AuditTap);
    }
}
```

`Filter`, `Predicate`, `Tap`, `Hook`, `NamedPipeline` and `Pipeline` each take
the type as a parameter, which is `Payload` when you leave it out. The rules
stay the same: `run` works on a clone of the input, only a Filter writes, a
Tap failure is recorded and the run goes on, and the labels are the same. A
step for another type is a compile error. A step contract takes Predicates of
that type (`Conditions<Order>`). Lineage is kept only if the type
implements `PipelineData::stamp`.

The whole example is in [examples/typed_pricing/](examples/typed_pricing/):

```bash
cargo run --example typed_pricing
```

A typed pipeline has no map to look keys up in, so it is faster: on the
pricing pipeline 0.024 µs a run against 0.18 µs with a Payload, and for 50
writes 0.46 µs against 4.3 µs (Apple Silicon, release build).

## Async steps

A step that waits, such as one that calls a service, implements `AsyncFilter`
or `AsyncTap`, and returns a boxed future:

```rust
use codeupipe::{AsyncFilter, Payload, StepFuture};

pub struct FetchPriceFilter;

impl AsyncFilter for FetchPriceFilter {
    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {
        Box::pin(async move {
            // Await your own I/O here.
            payload.insert("price", 100.0);
            Ok(())
        })
    }
}
```

It goes into the same `Pipeline`, with the same methods as a sync step. Run
it with `run_async`. `DiscountFilter` here is a sync Filter:

```rust
use codeupipe::{Payload, Pipeline};

let mut pipeline = Pipeline::new();
pipeline.add_filter(FetchPriceFilter);
pipeline.add_filter(DiscountFilter::new(0.1));

let result = pipeline.run_async(&Payload::new()).await?;
```

- `run` is for sync steps and Hooks. With an async one, also in a nested
  pipeline, it runs nothing and fails with `AsyncStepInSyncRun`.
- `run_async` runs sync and async steps and Hooks. The crate brings no async runtime:
  your executor drives it.
- With the caller's State it is `run_async_with_state(&input, &mut state)`.

A Hook that waits implements `AsyncHook`, and goes to the same `use_hook`.
Implement the methods that you need:

```rust
use codeupipe::{AsyncHook, HookFuture, Payload};

pub struct AuditHook;

impl AsyncHook for AuditHook {
    fn after<'a>(&'a self, step: Option<&'a str>, _payload: &'a Payload) -> HookFuture<'a> {
        Box::pin(async move {
            // Await your own I/O here.
            println!("after {step:?}");
        })
    }
}
```

`run_async` awaits each Hook before it goes on, in the order they were added.

## Names

The names are the names of the contract.

| Contract | Rust |
|---|---|
| `add_filter`, `add_valve`, `add_tap`, `add_pipeline`, `use_hook` | the same, for sync and async steps and Hooks |
| `run_async(p)`, `run_async(p, state)` | `run_async(&p)`, `run_async_with_state(&p, &mut state)` |
| `run(p)`, `run(p, state)`, `state`, `labels` | `run(&p)`, `run_with_state(&p, &mut state)`, `state()`, `labels()` |
| `observe(timing, lineage)` | `observe(timing, lineage)`, two `bool`s |
| `get`, `has`, `insert`, `remove`, `merge`, `copy`, `to_dict`, `with_trace` | the same |
| `trace_id`, `lineage` | `trace_id()`, `lineage()` |
| Hook: `before`, `after`, `on_error` | the same |
| A named pipeline: `class PricingPipeline(Pipeline)` | `impl NamedPipeline for PricingPipeline`, then `Pipeline::named(PricingPipeline)` |

`Filter`, `Predicate`, `Tap` and `Hook` are traits. The methods of `Hook` do
nothing unless you implement them.

## Differences from Python and TypeScript

- **A Filter gets `&mut Payload`.** It writes in place, as the Payload is
  changed in place in TypeScript, and returns `Ok(())`. A Tap, a Predicate and
  a Hook get `&Payload`, so **only a Filter can write, and the compiler checks
  it**. A Hook's `on_error` sees the Payload as the failing step left it.
- **What the contract refuses when a step is added is a compile error.** A
  closure is not a Filter, and `add_valve(filter, predicate)` does not
  type-check. The doc tests in `src/lib.rs` check this.
- **`get` gives `Option<&Value>`.** Absent is `None`. A default is
  `.unwrap_or(...)`. `Value` is JSON-shaped, with one number type: `1` and
  `1.0` are the same value.
- **An async step or Hook implements its own trait** (`AsyncFilter`,
  `AsyncTap`, `AsyncHook`), as Rust has no way to tell from `call` alone. A type implements one of the two,
  not both.
- **Steps and Hooks are `Send` and `Sync`**, so that one pipeline can serve
  many threads. Use `Arc` and `Mutex` to share a value, not `Rc` and
  `RefCell`. `run_async` also needs the payload type to be `Send` and `Sync`.
- **A step can run its own pipeline again.** `Pipeline::run` takes `&self`,
  so a step can hold the pipeline that it is in (an `Arc`), and each run writes
  into a State of its own. Rust has no optional argument, so the run with the
  caller's State is `run_with_state(&input, &mut state)`.
- **`state()` gives an `Arc<State>`**: the State of the run that started last,
  as a snapshot that a later run does not change. Keep it in a variable to
  borrow from it (`let state = pipeline.state();`). Its errors are
  `Arc<dyn Error>` (`SharedError`), so that a State can be cloned.
- **A failure is an `Err`.** A panic is not a failure: it is not caught, and
  a panicking Tap stops the run.
- **`copy()` is deep.** A value shared by two Payloads could not be changed in
  place anyway, so the behaviour is the same as the shallow copy of the
  contract.
- **The label** is the type name without its path or generic arguments. It
  comes from `std::any::type_name`, whose exact text Rust does not promise to
  keep the same; the tests check it.
- **A payload of your own** is a type parameter of each primitive (see
  above), as in TypeScript. Python takes any object with `copy()`.
- **Timing in WebAssembly.** `std::time::Instant` panics on
  `wasm32-unknown-unknown`. Timing is off by default, so a pipeline runs
  there as long as `observe(true, ...)` is not called.

## Development

The Rust packages are one Cargo workspace. At the root of the repository:

```bash
cargo test                   # the tests, and the doc tests
cargo clippy -- -D warnings
cargo fmt --check
cargo run --example pricing
cargo run --example typed_pricing
```

One primitive is in each file, and the file name is the type name in
snake_case.

## License

Apache License 2.0.
