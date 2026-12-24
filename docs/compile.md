<!-- Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe. -->
# Compile: what it guarantees

`codeupipe.compile` turns a live `Pipeline` into plain Python with no framework
import. The compilers for
[TypeScript](../packages/codeupipe-compile-ts/README.md),
[Rust](../packages/codeupipe-compile-rs/README.md) and
[Go](../packages/codeupipe-compile-go/README.md) have pages of their own. This
page says what the Python compiler lowers, what it refuses, and what the
compiled code does not have.

**The rule: anything that compiles behaves the same as the dynamic `run`.
Anything that cannot is refused at compile time, with the step named.** A
shape that compiles "successfully" and then behaves differently is a bug.

There are two modes. Pick per pipeline:

| | fast (default) | observable (`observe=True`) |
|---|---|---|
| compiled entry point | `run(data)` | `run(data, state=None, hooks=None, timing=False, trace_id=None)` |
| output | same as dynamic | same as dynamic |
| State (executed, skipped, errors, timings) | no | yes, into the `state` dict |
| Hooks | refused | yes, same order as dynamic |
| layouts | `steps`, `inline` | `steps` only |
| conformance | no case fails; those about State and Hooks are partial (not observable) | no case fails; one is partial, as compiled code has no Pipeline object to ask for its last State |
| 10 filters, µs per run (dynamic: 4.92) | 0.84 steps, **0.58 inline** | 1.95 |
| 10 filters + a Hook (dynamic: 5.96) | refused | 3.03 |

```python
from codeupipe.compile import build_export_pipeline_v2

out = build_export_pipeline_v2(write=False).run(Payload({
    "pipeline": pipeline,
    "lowering": "steps",      # or "inline": one flat run(), ~2x faster again
}))
out.get("files")              # [{"path": ..., "content": ...}], exposing run(dict) -> dict
```

## From the command line

```bash
python -m codeupipe.compile app.pipelines:checkout --out build/checkout
python -m codeupipe.compile app.pipelines:checkout --out build/checkout --lowering inline
python -m codeupipe.compile app.pipelines:checkout --out build/checkout --observe
```

`module:name` is a `Pipeline`, a function that builds one, or a named
`Pipeline` type. The package is written under `DIR/src/steps/`, and each
file written is printed. A directory that is not empty is refused unless
`--overwrite` is given (which adds and replaces files but removes none, so
steps deleted from the pipeline leave their old modules behind).

With no `module:name`, every pipeline listed under `compile` in
`cup.config.json` is compiled ([config.md](config.md)).

Exit code: **0** compiled, **1** refused (the message names the step and the
fix), **2** the command could not run. Nothing is written on 1 or 2. Tests:
[tests/compile/test_cli.py](../tests/compile/test_cli.py).

## Step labels in compiled code

A step has a label, the name of its class (`Validate`, `Validate#2` from the
second use; conformance/API.md). A label is not an identifier, so compiled
code never uses it as a name: each step gets a generated module and
function, `step_01_validate`, `step_02_validate`, and the label appears only
as a string in State and in Hook calls. That also rules out
every collision between a step and a builtin, a module global or the
generated `run()` (scorecard findings F3–F8).

## What lowers

| Shape | Static form | Checked by |
|---|---|---|
| Filter (`call`) | a function `dict -> dict` | conformance, parity spike |
| Valve (predicate object: `test(self, payload)`) | `if step_NN_predicate(data): data = step(data)`, the predicate's literal settings compiled in as `_when_<attr>` constants | conformance, parity spike, `test_export_instance_config` |
| Tap (`observe`) | the call wrapped in `try/except Exception` (Plane B: never halts) | conformance, `test_export_pipeline` |
| Nested Pipeline (a named `Pipeline` type) | its steps flattened in place; reported as the one nesting step | conformance, `test_export_pipeline` |
| Step contract (`requires`, `ensures`) | `if not (condition): raise` around the step, or around the steps of a pipeline. Below | conformance, `test_export_contracts` |
| Literal instance settings (`self.key` holding a str, number, ...) | compiled in as constants | `test_export_instance_config` |
| Type hints on a step (`Payload[Reads] -> Payload[Writes]`, hinted locals) | erased: compiled code carries no hints and never imports their names | `test_export_typed_steps` |
| Payload ops `get insert remove merge has to_dict copy` | dict operations; a write is an in-place statement (`data[k] = v`) | `test_rewrite_payload_ops_filter` |
| The Payload parameter under any name (`call(self, order)`, `test(self, p)`) | the same, followed by its name: an unrelated local called `payload` stays separate | `test_export_parameter_name` |
| Async step (async `call`, async `observe` of a Tap, async `test` of a Valve's predicate) | an `async def` awaited in `run`, which is then `async def run` (below) | `test_export_async`, `conformance/cases/compiled_async.json` |
| Async Hook (a coroutine `before`, `after` or `on_error`), observable mode | awaited through `_settle` in `run` | `test_export_async` |

Evidence: every conformance case that compiled code can play, on both layouts (`python:static-steps`,
`python:static-inline`), and the parity spike at 2400/2400 inputs.

## Async steps

A pipeline with an async step, an async Valve predicate or an async Hook
exports as **`async def run`**. It is called with `await` (or `asyncio.run`):

```python
import asyncio
result = asyncio.run(run({"price": 100.0}))                 # fast
result = asyncio.run(run(data, state=state, hooks=[h]))     # observable
```

- Each async `call` (and an async Tap's `observe`, and an async predicate's
  `test`) is awaited in place. Sync steps stay sync inside that run, as in
  the dynamic `run_async`.
- Each Hook method is awaited when it is a coroutine. A sync Hook passed to
  an async run is fine: its `None` return is not awaited.
- A failing async Tap is contained as a sync one is (Plane B). A failing
  async step raises, and `on_error` fires as for a sync failure.
- A pipeline with no async step, predicate or Hook is exported exactly as
  before: `def run(data)`, no `async`, no `await`.
- Both layouts (`steps` and `inline`) support async steps. In `inline`, an
  async step is always its own `async def`, awaited, so that its body keeps
  the `await`s.

The dynamic `run()` is unchanged: it still raises `AsyncStepInSyncRun` for an
async pipeline. Use `run_async()` to compare.

**Known difference: an async Valve predicate.** The dynamic `run_async` does
not await a predicate's `test`: it gets a coroutine, which is truthy, so the
Valve always runs its filter. The compiled `run` awaits the predicate and
gives the answer `test` returns. So for an async predicate the two differ
until the core awaits it. A sync predicate, the case in the Predicate
contract, is identical in both.

## What is refused

`UnsupportedFilterShape` is raised at compile time, naming the step. Tests:
[tests/compile/test_export_refusals.py](../tests/compile/test_export_refusals.py)
and the older shape tests beside it.

| Shape | Why there is no static form | What to do |
|---|---|---|
| **Hooks**, in the fast mode | the fast code has no lifecycle to hook into | compile with `observe=True`, or remove them |
| **Hooks on a nested pipeline**, in either mode | they belong to the inner run, which is flattened away | move them to the top-level pipeline |
| `observe=True` with `lowering="inline"` (`ValueError`) | inline writes the payload in place, so a Hook holding it would see later steps' writes | use the default `steps` layout |
| **`payload.trace_id`, `payload.lineage`, `payload.with_trace`** | a plain dict carries neither | keep the step dynamic |
| any other attribute of the Payload parameter (`payload._data`, `order.price` on a type of your own, ...) | same: only the operations above have a dict form. The refusal names the parameter as the step wrote it | use a compilable operation, or keep a step over a type of your own dynamic |
| callables or objects on `self` (filter, predicate, or condition of a step contract), steps writing `self.x` | no source or literal to compile in | literal settings (predicates and filters are module-level classes anyway: the runtime refuses anything else) |

## Step contracts in compiled code

Compiled code checks step contracts (conformance/API.md, "Step contracts") in
both modes and both layouts, at the same places as the live run.

- **A `KeyPredicate`** becomes an expression on the dict, such as
  `"price" in data`.
- **A Predicate of your own** is compiled as that of a Valve is, into a module of
  its own: `condition_01_not_negative_predicate.py`. One that cannot be
  compiled is refused, and the message names the step, the side and the
  condition.
- **The error** is `StepContractError`, with the same text, `step`, `side` and
  `condition`. The package has its own class, because it imports no framework:
  `from <package> import StepContractError`.
- **Only a pipeline that has a step contract gets this code.**

Measured on one Windows PC, 10 Filters that each add 1, with one `requires` and one
`ensures` on each: 0.34 µs becomes 1.14 in the `steps` layout, 0.24 becomes 1.03 in
`inline`, and 0.62 becomes 1.49 with `observe=True`. So about 0.04 µs for each
check.

## What the fast mode gives up

The fast mode produces the same **output**. It does not produce:

- **State**: no executed / skipped / errors / timings.
- **Hook calls** (refused, above).
- **Tap errors**: contained, as in the dynamic runtime, but not recorded.
- **Nested pipeline names**: flattened away.

So conformance can judge the fast targets only on output, Taps and an
unchanged caller input: they pass the State and Hook cases as ✅\* (partial).

## Observable mode (`observe=True`)

```python
out = build_export_pipeline_v2(write=False).run(Payload({"pipeline": pipeline, "observe": True}))
# ... write out.get("files"), then:
state = {}
result = run(data, state=state, hooks=[AuditHook()], timing=True, trace_id="req-42")
state["executed"], state["skipped"], state["errors"], state["timings"], state["trace_id"]
```

It reproduces the dynamic run's observable behaviour exactly, and the
`python:static-observe` conformance target checks it
([MATRIX.md](../conformance/MATRIX.md)):

- **State** is written into the `state` dict you pass (reset each run):
  `executed`, `skipped`, `errors` as `(name, error)`, `timings` (only with
  `timing=True`), and `trace_id` as passed. Omit `state` if you only want
  Hooks.
- **Hooks** are called `before(step, data)`, `after(step, data)`,
  `on_error(step, error, data)`, with `step=None` for the pipeline, in the
  contract's order (conformance/API.md). They receive the **dict**, not a
  `Payload`: `.get` works, but treat it as read-only, and `trace_id` is on
  `state`, not on the data.
- **Hooks are passed at run time**, since the compiled code imports no
  framework and cannot rebuild hook objects. If the source pipeline had
  Hooks, the module lists them in `SOURCE_HOOKS` and `run()` **raises
  `TypeError` if `hooks` is omitted**, so they cannot be lost silently.
  Pass `hooks=()` to run without them on purpose.
- **Nested pipelines** run inline but report as the one step that nested
  them, in State and in Hooks, as dynamically. Their inner skips and Tap
  errors belong to the inner run and do not appear.
- **Tap failures** are recorded in `errors` and never reach `on_error`.
- Not carried: **lineage** (use `executed`).

Cost: 10 filters run in 1.95 µs against 0.84 for the fast per-step layout
and 4.92 for the dynamic run: about 2.5× faster than dynamic with the same
State and Hooks. With a Hook attached, 3.03 µs against 5.96.

## Testing compiled code

- **Fast mode:** the package is `run(dict) -> dict`, so test by output.
  The scorecard (`python -m scorecard.differential`) runs the dynamic and
  static forms on the same inputs and compares outputs, raised errors and
  input mutation.
- **Observable mode:** assert on the `state` dict and on a recording Hook,
  exactly as you would on `pipeline.state` and a Hook in the dynamic
  runtime. `tests/compile/test_export_observe.py` runs both forms side by side
  and asserts they match.
