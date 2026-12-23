<!-- Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe. -->
# codeupipe-compile for TypeScript

Writes a codeupipe pipeline as one plain TypeScript module with no import
of codeupipe. It reads the source and does not run it.

**The rule: code that compiles gives the same output as the pipeline. A
pipeline for which the compiler cannot keep that rule is refused, with the
place named.** A pipeline that compiles and then behaves in a different way
is a bug.

The compiler is a codeupipe pipeline:
[src/compile-pipeline.ts](src/compile-pipeline.ts). It depends on
`codeupipe` and on the `typescript` package, which it uses to read and
write code.

It is not on npm yet: the [README of the core package](../codeupipe-ts/README.md)
says how to install it from this repository.

```bash
npx codeupipe-compile src/pricing-pipeline.ts:PricingPipeline --out build/pricing.ts
```

Exit code: **0** the module is written, **1** the pipeline is refused (the
message names the place and the fix), **2** the command could not run.
Nothing is written on 1 or 2.

From TypeScript: `await compile(file, className, { outFile })` returns the
text of the module, and throws `CompileRefusal`.

## Example

The pricing example of the core package compiles to this module:

```ts
const cup_01_discount_filter_rate: number = 0.1;
function cup_01_discount_filter(payload: Map<string, unknown>) {
    const price = cup_get(payload, "price", 0) * (1 - cup_01_discount_filter_rate);
    return payload.set("price", Math.round(price * 100) / 100);
}

// ... one function for each step ...

export async function run(input: Record<string, unknown>): Promise<Record<string, unknown>> {
  const data = new Map<string, unknown>(Object.entries(input));
  cup_01_discount_filter(data);
  if (cup_02_when_at_least_predicate(data)) cup_02_mark_bulk_filter(data);
  try { cup_03_audit_tap(data); } catch { /* a Tap failure does not stop the run */ }
  return Object.fromEntries(data);
}
```

`run` takes a plain object and returns a new plain object. The object that
the caller gives is not changed.

## State and Hooks

The module also has `runObserved`: the same run, with State and Hooks.

```ts
import { newState, runObserved } from "./build/pricing.ts";

const state = newState();
const result = await runObserved({ price: 100, qty: 12 }, {
  state,
  hooks: [{ before: (step, data) => console.log("before", step, data.get("price")) }],
  timing: true,
  traceId: "req-42",
});
state.executed; // ["DiscountFilter", "MarkBulkFilter", "AuditTap"]
```

Each option can be left out.

- **State** has `executed`, `skipped`, `errors` (label and error), `timings`
  (label to seconds, with `timing`) and `traceId`. A run empties it first. A
  `State` of codeupipe can be given too.
- **A Hook** is an object with any of `before(step, data)`, `after(step, data)`
  and `onError(step, error, data)`. They are called in the order of the
  pipeline, and can be async. `step` is null for the pipeline itself. `data` is
  a `Map` to read, not a Payload: `get` of a missing key gives `undefined`.
- **A nested pipeline** is one step in State and in Hooks, as in the pipeline.
- **A pipeline with `useHook(new H())`** compiles to `runObserved` only, with
  the names of its Hooks in `SOURCE_HOOKS`. There is no `run`, and a call with
  no `hooks` throws a `TypeError`, so a Hook is not lost unseen. Give
  `hooks: []` to run without them.
- **A pipeline with `observe({ timing: true })`** has `timing` on by default.

## Step contracts

`run` and `runObserved` check the step contracts of the pipeline and its steps, at the same
places as the live run.

- **A `KeyPredicate`** becomes an expression, such as
  `typeof data.get("price") === "number"`. A Predicate of the project becomes a
  function.
- **The list is written in the class:** `requires = [new KeyPredicate("price")]`,
  or `this.requires = [new KeyPredicate(key)]` in the constructor. The compiler
  reads source, so it refuses a list that comes from another place.
- **The module exports `StepContractError`**, its own class with the same text,
  `step`, `side` and `condition`. Only a pipeline that has a step contract gets this
  code.

## What compiles

| Shape | Plain form |
|---|---|
| A pipeline class | `export async function run(input)`. The class extends `Pipeline`, and its constructor calls `super()` and then only adds steps |
| Filter (`call`) | A function on a `Map`. An `async call` is awaited |
| Valve | `if (predicate(data)) filter(data);` |
| Tap (`observe`) | The call in `try`/`catch`: a failure does not stop the run |
| Nested pipeline | Its steps, in place |
| Step contract (`requires`, `ensures`) | `if (!(condition)) throw new StepContractError(...)`, see [Step contracts](#step-contracts) |
| A Valve with `new KeyPredicate(key, type)` | A function that asks the `Map` |
| `useHook(new H(...))`, `observe({ timing: true })` | `runObserved`, see [State and Hooks](#state-and-hooks) |
| A setting of an instance (`this.rate`) | A constant, from the literal that `new DiscountFilter(0.1)` gives |
| `get`, `has`, `insert`, `remove`, `toDict`, `merge(new Payload(map))` | Operations on the `Map` |
| `const copy = payload.copy()` | A new `Map`, with the same operations. `merge(copy)` writes it back |
| An import of a step file | The same import, relative to the compiled file |

A step is made in the call that adds it: `this.addFilter(new X(...))`. The
arguments are literals: text, numbers, `true`, `false`, `null`, and lists
and objects of them.

## What is refused

| Shape | What to do |
|---|---|
| `observe` with `lineage: true` | Turn lineage off, or run the pipeline itself |
| A Hook on a nested pipeline | Add it to the outer pipeline |
| A Hook that is not made in the call (`useHook(hook)`) | Write `this.useHook(new H(...))` |
| A constructor of the pipeline that does more than add steps | Keep only `super()` and the `add...` calls |
| An argument that is not a literal, or a setting that the constructor computes | Give literal settings, and compute in the method |
| A step that assigns to `this`, calls its own helper method, or extends a class | Put the code of the step in one method of one class |
| A Filter that returns something that is not the Payload it was given | Return the payload, or a write on it |
| `withTrace`, `traceId`, `lineage` | Plain data has none of these. Run the pipeline itself |
| `payload.copy()` that no name keeps | Write `const copy = payload.copy()` |
| The Payload under another name, or given to other code | Use it only through its operations |
| `requires` or `ensures` that is not a list of `new ClassName(...)` in the class, or is a getter | Write the list there |
| A Tap or a Predicate that writes, an async Predicate | Only a Filter writes |
| A name that the step file declares beside the class | Move it to its own file and import it |
| An import with a name that the module exports, such as `run` | Give the import another name |
| A step class from a package | Compile steps whose source is in the project |

The tests for each refusal are in [tests/refusals.test.ts](tests/refusals.test.ts).

## What the compiled code does not have

- **State and Hooks in `run`.** It is the fast form: a Tap failure is
  contained, as in the pipeline, and not recorded. Use `runObserved`.
- **Lineage**, and a **Payload**: the caller gives and gets a plain object.
- **Your Hook classes.** Give `runObserved` an object that does the same.
- **A State on the pipeline.** You give the State to `runObserved`.

The conformance suite plays each case with `run` and with `runObserved`, and
fails when they differ. The target `typescript:static` passes every case that
compiled code can show.

The compiled module is like one instance of the pipeline: a setting that is
a list or an object is one value for every run.

## Differences from the Python compiler

Python has `python -m codeupipe.compile`. It reads a pipeline object that is
in memory. This compiler reads the source of a pipeline class. Python also
has an inline layout, and writes State and Hooks only when it is asked to
(`observe=True`). This compiler always writes both forms of the run.

## Development

The four TypeScript packages are one npm workspace. Run `npm ci` once, at
the root of the repository. Then, in this directory:

```bash
npm test             # builds the core package first, then runs the tests
npm run typecheck    # also checks the conformance runner
npm run build        # JavaScript and type files in dist/
python ../../conformance/run.py typescript:static
```

## License

Apache License 2.0.
