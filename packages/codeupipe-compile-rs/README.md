<!-- Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe. -->
# codeupipe-compile for Rust

Writes a codeupipe pipeline in Rust as plain Rust: a struct with one field
for each key that the steps use, and one function for each step, with no
codeupipe. It reads the source and does not run it.

**The rule: code that compiles gives the same output as the pipeline. A
pipeline for which the compiler cannot keep that rule is refused, with the
place named.** A pipeline that compiles and then behaves in a different way
is a bug.

The compiler is a codeupipe pipeline:
[src/compile_pipeline.rs](src/compile_pipeline.rs). It depends on
`codeupipe`, on `syn` to read Rust, and on `prettyplease` to write it.

The version is below 1.0: the package is not stable yet. It is not on
crates.io. Build it from this repository:

```bash
cargo install --path packages/codeupipe-compile-rs
codeupipe-compile src/pricing PricingPipeline --out src/pricing_compiled.rs
```

The paths are the files (or directories) of the pipeline and its steps; the
last argument is the name of the pipeline type. With no `--out`, the module
goes to stdout. Exit code: **0** the module is written, **1** the pipeline
is refused (the message names the place and the fix), **2** the command
could not run. Nothing is written on 1 or 2.

From Rust: `codeupipe_compile::compile(&paths, "PricingPipeline")` returns
the text of the module, or the `Refusal`.

## Example

The pricing pipeline of [tests/fixtures/pricing/](tests/fixtures/pricing/)
compiles to [tests/expected/pricing.rs](tests/expected/pricing.rs):

```rust
pub struct PricingData {
    pub price: Option<f64>,
    pub qty: Option<f64>,
    pub bulk: Option<bool>,
}

fn cup_01_discount_filter(payload: &mut PricingData) -> Result<(), StepError> {
    let price = payload.price.unwrap_or(0.0) * (1.0 - 0.1);
    payload.price = Some(::core::convert::Into::into((price * 100.0).round() / 100.0));
    Ok(())
}

// ... one function for each step ...

pub fn run(input: &PricingData) -> Result<PricingData, StepError> {
    let mut payload = input.clone();
    cup_01_discount_filter(&mut payload)?;
    if cup_02_when_at_least_predicate(&payload) {
        cup_02_mark_bulk_filter(&mut payload)?;
    }
    let _ = cup_03_audit_tap(&payload);
    Ok(payload)
}
```

`run` takes the struct and returns a new one. The struct that the caller
gives is not changed. The body of each step is its own code, with each key
of the Payload as a field and each setting as its literal, so the Rust
compiler sees all of it.

**Text is not copied.** When a key is text, the steps work on a second
struct that borrows the caller's text (`SignupWork`, with a `Cow` for each
text field). A step that writes text owns it. At the end, `run` copies into
the output only the caller's text that no step wrote. A `String` setting is
made once, by a function of its own, and not at each run. See
[tests/expected/signup.rs](tests/expected/signup.rs).

## Step contracts

The module checks the step contracts of the pipeline and its steps, at the same
places as the live run.

- **Each condition is a function**, and a step with a contract gets one more, which
  makes the checks around the step. See
  [tests/expected/scale.rs](tests/expected/scale.rs).
- **The error is `StepContractError`**, a type of the module, with the same text,
  `step`, `side` and `condition`. Only a pipeline that has a step contract gets this
  code.
- **A condition does not give a key its type.** The steps do. When the steps make a
  key a number, the field is an `Option<f64>`, and `KeyPredicate("price", number)` asks
  only if it is there. A key that a condition reads as another type is a `Value`.
- **The list is written in the method:** `vec![Box::new(KeyPredicate::new(..)), ..]`. An
  argument is a literal, or a setting of the step (`&self.key`).

## What compiles

| Shape | Plain form |
|---|---|
| `impl NamedPipeline for P` (of `Payload`) | `pub fn run(input: &PData)`. `add_steps` only adds steps (a `let` for a setting is allowed; the setting must still be a literal) |
| Filter (`call`) | A function on `&mut PData` |
| `add_pipeline(Pipeline::named(T))` | The steps of `T`, in place |
| Valve | `if predicate(&payload) { filter(&mut payload)?; }` |
| `requires`, `ensures` | `if !condition(payload) { return Err(..); }`, see [Step contracts](#step-contracts) |
| A Valve with `KeyPredicate::new(key, type)` | A function that asks the field |
| Tap (`observe`) | `let _ = tap(&payload);`: a failure does not stop the run |
| A step made as `T`, `T { field: literal }` or `T::new(literal, ...)` | Each field of the step is a constant, from the literal; a `String` field is made once. `new` may keep a parameter as it is, or with `.to_string()`, `.into()`, `.to_owned()` or `String::from(..)` |
| `payload.get(K).and_then(Value::as_f64)` (or `as_bool`, `as_str`, or a closure `\|v\| v.as_f64()`) | `payload.k` (`payload.k.as_deref()` for text) |
| `payload.get(K).cloned()`, or `.and_then(Value::as_list)` / `as_map` | The field as a `Value` |
| `use_hook(H)` on the outer pipeline | `pub const SOURCE_HOOKS`, and `run_observed` only: there is no `run`, so a Hook is not lost unseen |
| `payload.has(K)` | `payload.k.is_some()` |
| `payload.insert(K, v)` | `payload.k = Some(v.into())` |
| `payload.remove(K)` | `payload.k = None` |
| The arguments of `format!`, `println!` and other macros | Read and rewritten as code |
| `use` items of a step file that are not of codeupipe or of the project | The same `use`, in the module |

A key `K` is text in the code: a literal, or a setting that the pipeline
gives as text. Its field has the name of the key; a character that a Rust
name cannot have becomes `_`.

**The type of a key.** A key is a number (`f64`), true or false (`bool`) or text (`String`) when
each typed read and each write of it shows that one type. Each other key is a `Value`,
which the module defines itself: a list, a nested object, null, a key with two
types, or a key that the code only tests with `has` or reads with `.cloned()`. An
integer is a number, as in the Payload.

- **A read shows a type** with `as_f64`, `as_bool` or `as_str`.
- **A write shows a type** when the compiler can follow the value to a literal, a
  setting, a typed read, a `format!`, a comparison, a cast such as `as f64`, or a
  name with a written type (`let total: f64 = ..`). It follows names, arithmetic,
  `if let`, `match`, `?`, and common methods such as `unwrap_or`, `map` and `round`.
- **A write that shows no type makes the key a `Value`.** A copy with `.cloned()` is
  one, and so is a length (`list.len()`). A `Value` holds what the step wrote, so a
  later read gives what the live run gives. It is slower than a plain field: to have
  a number, write `list.len() as f64`.

A `Value` key borrows the caller's value until a step writes it, as text does. Each field is an
`Option`, because a Payload can lack a key.

## What is refused

| Shape | What to do |
|---|---|
| `observe(..)` with lineage | Turn lineage off, or run the pipeline itself |
| A Hook on a nested pipeline | Add it to the outer pipeline: the inner steps are compiled in place |
| A nested pipeline made in another way than `Pipeline::named(T)`, or nested in itself | Make it as `Pipeline::named(T)` |
| A pipeline of a type of your own (`NamedPipeline<Order>`) | It is plain data already |
| A setting that is not a literal, or that the constructor computes | Give each setting as a literal, and compute in the method of the step |
| A key that is not text in the code | Write the key, or give it as a setting |
| `payload.get(K)` with neither `.and_then(Value::as_...)` nor `.cloned()` | Read the key with its type, or clone it |
| `requires` or `ensures` that is not `vec![Box::new(..), ..]` | Write the list in the method |
| A macro in the `impl` of a step that adds methods | Write the methods there |
| `payload.copy()` that no name keeps | Write `let copy = payload.copy();` |
| A merge of a Payload from elsewhere | Merge a copy, or `&Payload::from_map(Map::from([..]))` |
| Another method of the Payload (`trace_id`, `lineage`...), or the Payload given to other code | Use it only through get, has, insert, remove, merge, copy and to_dict |
| A chain of writes (`payload.insert(..).insert(..)`) | Write one key in each statement |
| `self.method()`, or `self` used in another way | Put the code of the step in its method |
| A step with no source in the paths | Give the file of each step |

The tests for each refusal are in [tests/compile.rs](tests/compile.rs).

## The Payload as a whole

`to_dict`, `copy` and `merge` compile, and so does a key that holds two types
(its field is then a `Value`).

- When a step calls `to_dict`, the struct has one more field, `cup_other`,
  for the keys that no step names. Give them there to have them in the map.
- The map lists the keys of the fields first, in the order in which the steps
  use them, and then the others. The entries are those of the pipeline; only
  their order can differ.
- A field has one type. A key that the steps only write takes the type that
  they write, so the caller cannot give it a value of another type.

## What the compiled code does not have

- **Lineage.** There is no Payload to label.
- **Your `Hook` types.** A Hook reads a Payload, which compiled code does not
  have, so write what it does as an `Observer`, which reads the compiled
  struct: `run_observed(input, &mut observer)`. A pipeline with Hooks has no
  `run`; `run_observed(input, &mut ())` runs it with none, on purpose.
- **A State object on the pipeline.** `RunState` is the Observer that records
  `executed`, `skipped` and Tap errors, with a `trace_id` of the caller's. Each
  run empties it first, and two Observers are one as `(a, b)`. `run` watches
  nothing and costs nothing extra.
- **Timings unless asked for.** Set `RunState { timing: true, .. }` to have the
  time of each step in `timings`, or give your own `Observer` a `timing` that
  is `true` and a `timed`. A Tap is not timed, as in the pipeline. With timing
  off, no clock is read.
- **A Payload.** The caller gives and gets the struct.

## How fast

`cargo run --release --example bench` (Apple M1, best of 9 × 20,000, the
two alternated):

| Pipeline | `Pipeline::run` | Compiled | |
|---|---|---|---|
| pricing: 3 steps of arithmetic | 0.237 µs | 0.0017 µs | 140x |
| signup: 4 steps of text (trim, lower case, format) | 0.50 µs | 0.086 µs | 5.9x |

The more a step does, the less the pipeline costs next to it: with steps
of real work the gain is small. The large gain is for many runs of light
steps. The steps read the caller's text where it is. Text that no step writes is
copied once, into the output. That is much of the gain in signup.

## How it is checked

- [tests/same_output.rs](tests/same_output.rs): the modules of
  [tests/expected/](tests/expected/) are compiled into the test and give
  the output and the errors of the pipelines that they come from, on many
  inputs, and do not change their input. The greet fixture gives back the
  caller's note when its Valve does not run.
- [tests/step_contract.rs](tests/step_contract.rs): on 768 inputs, a pipeline with step
  contracts gives the errors, the State and the Hook calls of the live run.
- [tests/allocations.rs](tests/allocations.rs): a compiled run allocates
  only for the text that its steps make, and for the caller's text that it
  gives back as it is.
- [tests/compile.rs](tests/compile.rs): the compiler writes those modules
  (the code is compared, not its layout; `UPDATE_EXPECTED=1` writes them
  again), and refuses each shape above with its place.

## Conformance

`python conformance/run.py rust:static` compiles each shared case and judges
the plain code (build the compiler first: `cargo build --release`). The
cases that show ➖ are what the compiler cannot express yet.

## Not yet

- A `from_map`/`to_map` for a caller that has a Payload.
- `--keep`, to compute only the keys that the caller keeps
  ([#25](https://github.com/orchestrate-solutions/codeupipe/issues/25)).

## Development

A Cargo workspace of its own, as the linter. In this directory:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release --example bench
```

## License

Apache License 2.0.
