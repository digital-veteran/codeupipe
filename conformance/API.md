<!-- Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe. -->
# CUP API contract

This document defines the eight primitives, their operations, their
parameters, their defaults, and how they fail.

| Primitive | What it does |
|---|---|
| Payload | carries the data |
| Filter | changes the data |
| Predicate | asks a yes-or-no question about the data |
| Valve | joins a Predicate to a Filter |
| Tap | reads the data as it goes by |
| Hook | sees the lifecycle of a run |
| State | records what happened |
| Pipeline | runs the steps in order |

Python, TypeScript, Rust and Go implement it. Each runtime has the same
contract, with identifier casing in the style of its language, and the same
conformance cases judge it. The tables below show the Python names. The
TypeScript, Rust and Go names and differences are in "Runtimes".

## Principles

This contract is the reference, not any one language. A language differs from
it only when the language requires it, and the difference is written down in
"Runtimes".

1. **Uniform semantics, uniform vocabulary.** A concept has one name. There
   is no second way to do the same thing.
2. **Native idioms are deferred, not rejected.** Indexers, operators and map
   protocols are out of scope for now. If added later they must be pure
   sugar over this vocabulary and must not change any semantics below.
3. **Sync is the default; async is opt-in.** A sync caller must never pay
   for an event loop.
4. **Every rule here is checked.** Semantics by the conformance cases; the
   vocabulary by the runner, which may only use the operations named here.
5. **A feature enters the contract with a conformance case**, and Core
   holds nothing that is not in the contract.

## Payload — keyed data

Keys are strings. Values are JSON-shaped: null, bool, number, string, list,
map. There is one Payload type. **A write changes the Payload and returns
it.** `copy()` gives a separate Payload for the caller who wants to keep the
one they have.

| Operation | Meaning | Python |
|---|---|---|
| construct | from a native map (copied) | `Payload(d)` |
| get | value, or `default`, or absent | `get(k, default=None)` |
| has | key present, also for a null value | `has(k)` |
| insert | set `k = v` in this payload; returns it | `insert(k, v)` |
| remove | remove `k` from this payload; returns it | `remove(k)` |
| merge | write `other` into this payload, `other` wins; returns it | `merge(other)` |
| copy | a separate payload, same contents | `copy()` |
| to_dict | native map copy | `to_dict()` |
| with_trace | set the trace id on this payload; returns it | `with_trace(id)` |
| trace_id, lineage | observation | `trace_id`, `lineage` |

**Absent** is the language's null: `None` in Python.

Rules:

- `insert`, `remove`, `merge` and `with_trace` **change the receiver and
  return it**, so a step can write and return in one line:
  `return payload.insert(k, v)`.
- `copy()` is shallow: the two payloads have separate keys and share their
  values. Change a nested value by copying it first.
- The caller's input map is never changed (copied on construct).
- **`run` works on a copy of the Payload it is given**, so the caller's
  Payload is not changed either.
- **Only a Filter writes.** A Tap, a Hook and a Predicate read the
  Payload. To change the data, add a Filter. The linter is the guard
  (`CUP-I004`); the runtime does not check.
- A Tap, a Hook or a Predicate that wants its own changed version, or that
  keeps the Payload for later, takes a `copy()`.

### A type of your own

The Payload is the default, and the form that this contract, the
conformance cases and the compilers use: a map that any developer can read,
which shows that anything can go there. A pipeline can carry a type of your
own instead, such as the class or struct that your steps would use anyway.
Its Filters, Predicates, Taps and Hooks then take that type.

- **The Pipeline asks one thing of it: `copy()`**, for the copy that `run`
  works on. Every rule above stays the same.
- **Lineage is kept only by a type that has `_stamp(label)`** (`stamp` in
  Rust). For any other type, `observe(lineage=True)` does nothing: the run
  goes on, and `state.executed` still lists the steps.
- **The compilers read Payload operations only.** A step that uses a type of
  your own stays dynamic; the TypeScript compiler refuses it.

How each runtime spells it is in "Runtimes".

## Filter

`call(payload) -> payload`. A failure raises.

## Predicate — a yes-or-no question

`test(payload) -> bool`.

- A Predicate is an object. Its class gives it its name, and
  any setting (a threshold, a flag) is on the instance:
  `AtLeastPredicate("qty", 10)`. Functions, lambdas and closures are not
  Predicates.
- A Predicate reads the Payload and does not write to it.
- One Predicate can be used in many Valves.

## Valve — joins a Predicate to a Filter

A Valve is added with one call, the condition first:

    pipeline.add_valve(predicate, filter)

- When `predicate.test(payload)` is true, the Filter runs. When it is false,
  the Payload passes through unchanged and the step is recorded in
  `state.skipped`, not `state.executed`.
- The step has the label of its Filter (see "Step labels").
- `add_valve` is the one way to add a Valve. There is no Valve class for a
  user to make, and `add_filter` does not accept one.

## Tap — reads the Payload (Plane B)

`observe(payload)`, no return value. A Tap reads the Payload and does not
write to it. **A Tap failure never halts the pipeline:** the error is
recorded in `state.errors` under the Tap's label, the Tap still counts as
executed, and hooks are not notified.

## Hook — sees the lifecycle

`before(step, payload)`, `after(step, payload)`, `on_error(step, error, payload)`.
A Hook reads the Payload and does not write to it.

- `step` is the **step's label** (see "Step labels"). Pipeline-level
  events pass absent (`None`).
- `error` is the error itself (never just its message).
- Order on success: `before(pipeline)`, then for each filter or Valve
  `before(step)`, `after(step)`, then `after(pipeline)`. Taps get no hook
  events.
- Order on a filter failure: `… before(step)`, `on_error(step)`,
  `on_error(pipeline)`. No `after` events follow.

## State — what happened in one run

`executed` (labels, in order), `skipped` (labels), `errors`
(label + error), `timings` (label → seconds, when timing is on). **A failed
run keeps the steps that completed before the failure.**

**A State belongs to one run, not to the Pipeline.**

- Each run writes into a State of its own. Two runs of one Pipeline that
  are in progress at the same time never write into the same State.
- The caller can give the State: `run(p, state)`. The run writes into that
  State. This is how a caller with more than one run at a time gets the
  State of each run. The caller gives a new State for each run.
- With no State from the caller, the run makes a new one.
- `state` on the Pipeline is the State of the run that started last, with
  a State from the caller or not. It is for a caller that has one run at a
  time.

## Pipeline

| Operation | Python |
|---|---|
| construct | `Pipeline()` |
| add a filter | `add_filter(f)` |
| add a valve | `add_valve(predicate, filter)` |
| add a tap | `add_tap(t)` |
| nest a pipeline | `add_pipeline(p)` |
| add a hook | `use_hook(h)` |
| run (sync) | `run(p)`, `run(p, state)` |
| run (async, opt-in) | `run_async(p)`, `run_async(p, state)` |
| the State of the run that started last | `state` |
| timing and lineage | `observe(timing=True, lineage=False)` |
| each step's label, in order | `labels` |

- **Steps are not named by hand.** State and Hooks report each step's label.
- **`run` is synchronous** and never starts an event loop. If it meets an
  async step it raises `AsyncStepInSyncRun` rather than silently paying for
  a loop.
- A nested pipeline is one step: its label appears once in the parent's
  State.
- **Timing and lineage are off by default.**

## Step contracts — what a step requires and ensures

A step can say what it needs and what it promises, as two lists of
Predicates: `requires` and `ensures`. Each run checks them. A step with
neither runs with no checks.

    class DiscountFilter:
        requires = (KeyPredicate("price", "number"),)
        ensures = (KeyPredicate("price", "number"),)

Put them where data comes in: `requires` on the Pipeline for its input, and
`ensures` on a step that loads data. On other steps they are for a value that is
costly to get wrong or hard to trace
([why](../docs/contracts-plan.md#where-to-put-one)).

**This document is "the contract". The lists on a step are always called a
"step contract".**

| | `requires` | `ensures` |
|---|---|---|
| Filter, also in a Valve | asked before `call` | asked after `call` |
| Tap | asked before `observe` | refused when added |
| Pipeline | asked of the input of the run | asked of its result |

- **Order for a Filter:** `before(step)`, `requires`, `call`, `ensures`,
  `after(step)`. For a Pipeline: `before(pipeline)`, `requires`, the steps,
  `ensures`, `after(pipeline)`.
- **The conditions are asked in order**, and the first that is false stops
  the check.
- **A false condition is a failure of the step**, a `StepContractError`. It is
  handled as any failure of a Filter is: the step is not in `state.executed`,
  and Hooks get `on_error(step)`, then `on_error(pipeline)`. For the Pipeline
  itself there is only `on_error(pipeline)`.
- **For a Tap** it is a Tap failure: `observe` is not called, the error is in
  `state.errors`, and the run goes on.
- **A Filter that its Valve skips is not checked.**
- **A nested pipeline** checks its own step contract. In the parent it fails as
  one step.
- **A condition that raises** fails the step with that error.
- **The error** has `step` (the label), `side` (`requires` or `ensures`) and
  `condition`. Its text is `DiscountFilter requires KeyPredicate(price, number)`.
  It never has the value. A condition of your own has the name of its class,
  with `#2` for the second of that class in the list.
- **The lists of a step are read once, when it is added.** Something that is
  not a sync Predicate is refused with a `TypeError`. A Pipeline reads its own
  when it runs or is nested.

`KeyPredicate(key, type)` is true when the Payload has the key and the value
has the type: `null`, `bool`, `number`, `string`, `list` or `map`. `true` is
not a number. With no type, the key is only there, also with a null value. It is a
Predicate like any other, so a Valve can have it. A key that can be missing is
not in `requires`: read it with a default, or put the Filter in a Valve.

Compiled code makes the same checks. A compiler that does not write them
refuses a pipeline that has a step contract.

A misspelled `require` is only an attribute, and no run checks it. The
invariant linter finds it (`CUP-I010`). The wiring linter follows the keys from
step to step and warns of one that nothing gives:
`python -m codeupipe_lint.wiring app.pipelines:checkout`.

## Step labels

A step is reported by a label. The label is the name of the step's class:
`add_filter(ValidateFilter())` gives the label `ValidateFilter`. State and
Hooks report this label. A step is not given a name by hand:
`add_filter(f)`, not `add_filter(f, name)`.

- **A second use gets a number.** When the same label is in one pipeline
  more than once, the second is `ValidateFilter#2`, the third
  `ValidateFilter#3`.
- **A Valve** has the label of its Filter.
- **A nested pipeline** has the label of its class. Make it a named type
  (`class UserOnboarding(Pipeline)`), so that the label says what it is. A
  plain `Pipeline` that is nested has the label `Pipeline`.
- A label is for people and for records. It does not say where the class is
  defined, and two classes with the same name in different modules have the
  same label.

### What is refused when a step is added

A step must have the method of its role. `add_filter` needs `call(payload)`,
`add_tap` needs `observe(payload)`, `add_valve` needs a predicate with
`test(payload)` and a Filter with `call(payload)`, and `add_pipeline` needs a
Pipeline. A value without that method (a lambda, a plain function) is
refused with a `TypeError` that names the method.

### What the linter flags

A step that is a lambda, a function, a class defined inside a function, or a
plain nested `Pipeline` cannot be imported and tested alone, and its label
says little. The linter flags these when the code is written:
`python -m codeupipe_lint.anonymous_steps <paths...>`. One line per finding,
`path:line:col  CUP-A00N slug  message`; exit 1 when it finds any. An
intentional one is suppressed with a `cup: allow-anonymous` comment. Rules
and limits:
[packages/codeupipe-lint/README.md](../packages/codeupipe-lint/README.md).

**Conformance.** The shared cases name their steps; the runner builds every
step, so it maps each reported label back to the case's step name. A label
that is wrong, or differs between the dynamic run and compiled code, does not
map and fails the comparison.

## Not in the contract yet

- **Native idioms** (principle 2): the `Mapping` protocol, indexers,
  operators.
- **Parallel steps and streaming.** They join the contract when conformance
  cases exist for them.
- **Detaching async Taps** from the result. It needs its own decision, since
  it changes timing for callers who wait on a Tap's side effect.
- **Other runtimes.** A runtime in another language is written to this
  contract and added with its conformance runner.

## Runtimes

| | Python | TypeScript | Rust | Go |
|---|---|---|---|---|
| Package | `packages/codeupipe` | `packages/codeupipe-ts` | `packages/codeupipe-rs` (crate `codeupipe`) | `packages/codeupipe-go` (package `codeupipe`) |
| Names | snake_case | camelCase: `addFilter`, `addValve`, `toDict`, `withTrace`, `traceId`, `onError` | snake_case, as Python | PascalCase: `AddFilter`, `AddValve`, `ToDict`, `WithTrace`, `TraceID`, `OnError` |
| Run | `run` is sync. `run_async` is opt-in | One `run`. It returns a Promise. A step can be sync or async | `run` is sync, and `run_with_state` for the caller's State. `run_async` is opt-in and runs both kinds of step. An async step implements `AsyncFilter` or `AsyncTap`, and an async Hook `AsyncHook`. Steps and Hooks are `Send` and `Sync` | `Run(ctx, p)` is sync, and `RunWithState(ctx, p, state)` for the caller's State. Go needs no async run |
| Absent | `None` | `null` | `None` from `get`; `Value::Null` is a JSON null | `nil` from `Get`, for an absent key and for a JSON null; `Has` tells them apart |
| Label of a step | `type(step).__name__` | `step.constructor.name` | The name of the step's type, from `std::any::type_name` | The name of the step's type, from `reflect` |
| Compile | `codeupipe.compile` | `packages/codeupipe-compile-ts` | `packages/codeupipe-compile-rs`: a struct with one field for each key | `packages/codeupipe-compile-go`: a struct with one field for each key |
| Linter | `packages/codeupipe-lint` | `packages/codeupipe-lint-ts` | `packages/codeupipe-lint-rs` | `packages/codeupipe-lint-go` |
| Step contracts | `requires` and `ensures`, a tuple or a list | Properties `requires` and `ensures`, a list | Methods `requires` and `ensures` of the trait, which give `Conditions`: a `Vec<Box<dyn Predicate>>` | Methods `Requires()` and `Ensures()`, which a step can have or not, and which give a `[]codeupipe.Predicate` |
| A type of your own | Any object with `copy()` | `class Order implements PipelineData<Order>`, then `new Pipeline<Order>()`, `Filter<Order>` | `impl PipelineData for Order {}`, then `Pipeline<Order>`, `Filter<Order>` | A type with `Copy() *Order`, then `NewPipelineOf[*Order]()`, `FilterOf[*Order]` |

Notes on TypeScript:

- **Principle 3.** JavaScript always has an event loop, so there is no
  second entry point. Inside `run`, a step that returns a value and not a
  Promise is not awaited.
- **A function is not a step.** Every JavaScript function has a `call`
  method, so a step must be an object.
- **Conditions of a step contract** must be sync. The type check says so, and a
  `test` that gives a promise fails the step: a promise is never false.
- **Labels in minified code.** A minifier changes class names. A label is
  then the changed name, unless the build keeps class names. A class with no
  name has the label `anonymous`.
- **State and concurrent runs.** Two runs of one pipeline at the same time
  each write to their own State. `state` is the State of the run that
  started last.

Notes on Rust:

- **Refused when added, at compile time.** A closure is not a step, the
  arguments of `add_valve` are in one order only, and a Tap, a Hook or a
  Predicate gets `&Payload`, so it cannot write. Each is a type error.
- **A Filter changes the Payload in place.** `call(&self, &mut Payload)`
  returns `Result<(), StepError>`. A failure is an `Err`; a panic is not a
  failure of the step and is not caught.
- **Values.** A value is a `Value`: null, a bool, a number (`f64`), a string,
  a list or a map that keeps the order of its keys, as JSON has.
- **A State for each run.** `run(&self, …)` takes the pipeline by shared
  reference, so a step can hold the pipeline that it is in (an `Arc`) and run
  it again. The run with the caller's State is
  `run_with_state(&input, &mut state)`. `state()` gives an `Arc<State>`: the
  State of the run that started last, once it has ended, as a snapshot.
  [docs/rust-plan.md](../docs/rust-plan.md) has the plan.
- **Step contracts.** A misspelled `require` in the `impl` of the trait, `ensures`
  on a Tap and a condition that is not a Predicate are compile errors. A Predicate
  gives a `bool`, so a condition cannot fail with an error. A pipeline with a
  step contract is a `NamedPipeline`.
- **A type of your own** is a type parameter of each primitive, with
  `Payload` as its default, so a step for one type in a pipeline of another
  is a compile error. TypeScript does the same with its type check.

Notes on Go:

- **`ctx` comes first.** Each step method and `Run` take a
  `context.Context`, as Go code that can wait does. The Pipeline gives it to
  each step and does nothing else with it: a cancelled `ctx` does not stop a
  run between steps. So the contract does not change.
- **Refused when added, at compile time.** A function is not a step, and the
  arguments of `AddValve` are in one order only: each is a type error. A nil
  step compiles, and is refused with a panic when it is added. Go has no
  pointer that only reads, so a Tap, a Hook or a Predicate that writes is the
  linter's rule (`CUP-I004`), as in Python and TypeScript.
- **Values.** A value is an `any` in the shapes that `encoding/json` gives:
  `nil`, `bool`, `float64`, `string`, `[]any`, `map[string]any`. A number of
  another Go type is kept as a `float64`. The keys have no order.
- **Step contracts.** Go says nothing about a `Requires` that the Pipeline cannot
  read: one with another result, or with a pointer receiver on a step that is not
  a pointer. Such a step is refused with a panic when it is added, and so is
  `Ensures` on a Tap. A `Require` is the linter's rule (`CUP-I010`). A Predicate
  gives a `bool`, so a condition cannot fail with an error. A pipeline with a step
  contract is a `NamedPipeline`, which reads it when it is made.
- **A State for each run.** A Pipeline can be run from many goroutines at
  the same time, and each run writes into a State of its own. `State()` is
  the State of the run that started last, once it has ended, as in Rust.
- **A type of your own.** Go has no default type parameter, so each
  primitive has a generic form (`FilterOf[P]`) and a short name for the
  Payload (`Filter` is `FilterOf[*Payload]`, the same type).
  [docs/go-plan.md](../docs/go-plan.md) has the plan.
