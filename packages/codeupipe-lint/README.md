<!-- Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe. -->
# codeupipe-lint

Three linters for codeupipe pipelines, in Python: anonymous steps,
invariants, and wiring. Standard library only; depends on `codeupipe`.

```bash
pip install codeupipe-lint
```

## Using a part of the rules

Each rule can be switched off. There are three ways.

| For | How |
|---|---|
| One line | A comment on the line: `# cup: allow-anonymous`, `# cup: allow-mutation`, `# cup: allow-state-read`, `# cup: allow-outside-write`, `# cup: allow-shared-file`, `# cup: allow-name`, `# cup: allow-plain`, `# cup: allow-unchecked-contract`, `# cup: allow-wiring`. A comment that allows no finding is itself a finding (CUP-I009) |
| Some files | `--exclude GLOB`, or `lint.exclude` in `cup.config.json` |
| The whole project | `--disable RULE`, or `lint.disable` in `cup.config.json` |

```bash
python -m codeupipe_lint.invariants --disable CUP-I005 src
```

A rule id that does not exist is an error. A rule of another linter can be
in the list: each linter uses the ids that are its own.

## Anonymous-step linter

A step is reported by the name of its class (conformance/API.md, "Step
labels"). A step that is a lambda, a function, a class defined inside a
function, or a plain nested `Pipeline` has no useful name and cannot be
imported and tested alone. This linter flags them when the code is written.

```bash
python -m codeupipe_lint.anonymous_steps <paths...>            # files or directories
python -m codeupipe_lint.anonymous_steps --exclude '*/tests/lint/fixtures/*' .
python -m codeupipe_lint.anonymous_steps --rules               # list the rule ids
```

Each finding is one line, and the message names the fix:

```
path:line:col  CUP-A001 lambda-step  Valve predicate is a lambda. Define it at module level (...) so it has a name in State and can be tested on its own.
```

With no paths, this linter and the invariant linter read them from `cup.config.json`
([docs/config.md](https://github.com/orchestrate-solutions/codeupipe/blob/main/docs/config.md)).

Exit code: **0** no anonymous steps, **1** anonymous steps found, **2** a
path could not be read.

From Python: `codeupipe_lint.anonymous_steps.lint_pipeline.lint_paths(paths, exclude=None)`
returns the result Payload (`findings`, `suppressed`, `errors`, `report`, `exit_code`).

### Rules

| id | slug | what |
|---|---|---|
| CUP-A000 | parse-error | the file could not be parsed or read |
| CUP-A001 | lambda-step | a lambda, or the result of a same-file function that returns one |
| CUP-A002 | local-function-step | a named function declared inside a function |
| CUP-A003 | local-type-step | a class declared inside a function, or an instance of one |
| CUP-A005 | unnamed-pipeline-step | a plain, unnamed `Pipeline` nested as a step; nested pipelines must be named Pipeline types |
| CUP-A008 | function-predicate | a named function as a Valve predicate. Predicates are objects with `test(payload)` (conformance/API.md, "Valve") |

A step is any argument of `add_filter`, `add_tap` or `add_pipeline` (on any
receiver), and the two arguments of `add_valve(predicate, filter)`. Anonymous values are followed through simple local
bindings (`x = lambda ..`) and through same-file factories (a function whose
return is anonymous, or a plain `Pipeline`).

### Suppression

A comment containing `# cup: allow-anonymous` (any text may follow)
suppresses a finding when it is on the finding's line, on the line of the
enclosing add or Valve call, or alone on the line directly above. Suppressed
findings are counted in the summary. Use it only where the anonymous step is
the point, as in a test of what the runtime does with one
(`tests/core/test_step_labels.py`).

### Limits

Names resolve lexically (innermost function scope out to the module; a
parameter, loop target or import shadows). A name bound two different ways
in one scope is not flagged. Not seen: `functools.partial`,
`type(...)`-built classes, steps built in another module.

### Layout

The linter is a CUP pipeline (dogfooding), built with `codeupipe` from
module-level filters, one class per file:

```
CollectFilesFilter -> AnalyzePythonFilter -> DropDisabledFilter
  -> ApplySuppressionsFilter -> FormatReportFilter
```

Tests mirror the source under `tests/lint/anonymous_steps/`; fixtures, each
marking its expected findings with `expect: CUP-A00N` comments, are under
`tests/lint/fixtures/python/`.

## Wiring linter

Does each step get the keys that it requires? This linter follows the keys of a
pipeline through its step contracts (conformance/API.md, "Step contracts"),
from the first step to the last, and runs no step. It **imports** each pipeline,
as the compiler does. Python only.

```bash
python -m codeupipe_lint.wiring app.pipelines:CheckoutPipeline
python -m codeupipe_lint.wiring --strict        # lint.pipelines in cup.config.json
python -m codeupipe_lint.wiring --rules
```

| Rule | Slug | What it flags |
|---|---|---|
| CUP-W001 | key-not-given | a step requires a key that nothing before it is sure to give, or a pipeline ensures one |
| CUP-W002 | key-of-another-type | a step requires a key as one type, and before that it has another |
| CUP-W003 | pipeline-not-checked | the pipeline has no `requires`, so any key can come from the caller and nothing can be said |

Each finding has the path and line of the class of the step, or of what
`module:name` names. A comment on that line allows it: `# cup: allow-wiring`.

**All three are warnings.** A step with no step contract can write a key, and the
linter cannot see that. So the exit code is **0**, or **1** with `--strict` when
there is a warning, or **2** when a pipeline could not be loaded.

- **It helps when most steps have a step contract.** With one only on the input
  of the pipeline there is little to follow.
- **It reads `KeyPredicate` only**, on a step or in a Valve. The last line of
  the report says how many conditions it did not read.
- **What a Filter in a Valve ensures does not count** for later steps, because
  the Filter can be skipped.
- **A Filter in a Valve has the key that the Valve asks for:**
  `add_valve(KeyPredicate("qty", "number"), ShippingFilter())`.
- **No warning is not a promise.** The linter believes what a step ensures, and
  a step can remove a key.

From Python: `from codeupipe_lint.wiring import lint_pipelines`.

## Invariant linter

The runtime cannot enforce every rule a pipeline depends on. This linter
checks the ones that are visible in the source. Python only for now.

```bash
python -m codeupipe_lint.invariants <paths...>
python -m codeupipe_lint.invariants --exclude '*/fixtures/*' .
python -m codeupipe_lint.invariants --rules
```

Same output and exit codes as the anonymous-step linter: one line per finding
with a message that names the fix; **0** clean, **1** violations found, **2**
a path could not be read. From Python:
`codeupipe_lint.invariants.lint_pipeline.lint_paths(paths, exclude=None)`.

| id | slug | what |
|---|---|---|
| CUP-I000 | parse-error | the file could not be parsed |
| CUP-I001 | payload-internals | a write through a Payload's `_data` (`payload._data[k] = v`, `payload._data.update(..)`, `del payload._data[k]`) |
| CUP-I002 | shared-value-mutation | an in-place change to a value that came from `payload.get(..)`: `payload.get("items").append(x)`, or the same through a local name, a nested key, or the loop variable of a `for` over it |
| CUP-I003 | state-read-in-step | a Filter (`call`) or Valve predicate (`test`) reaching pipeline State: `self.pipeline.state.executed`, `PIPELINE.state.errors`, or an attribute `__init__` set to a State |
| CUP-I004 | write-outside-filter | a Tap (`observe`), a predicate (`test`) or a Hook (`before`, `after`, `on_error`) that calls `insert`, `remove`, `merge` or `with_trace` on its payload |
| CUP-I005 | one-primitive-per-file | a second Filter, Predicate, Tap, Hook or named Pipeline class at module level in one file |
| CUP-I006 | primitive-file-name | the file of a primitive is not its class name in snake_case (`DiscountFilter` is in `discount_filter.py`) |
| CUP-I007 | primitive-role-suffix | the class name of a primitive does not end with its role: `Filter`, `Tap`, `Hook`, `Predicate` or `Pipeline` |
| CUP-I008 | logic-outside-primitive | **a warning.** A function, a class or the code at module level has logic (`if`, `a if c else b`, `match`, a loop, `try`) and is not a primitive |
| CUP-I009 | marker-allows-nothing | **a warning.** A `# cup: allow-...` comment that allowed no finding: the code that it was for is gone or has moved, or its kind has a spelling error |
| CUP-I010 | contract-not-checked | a step contract that no run checks: a name that is nearly `requires` or `ensures` (`require = (KeyPredicate("n"),)`), or a contract on a Predicate or a Hook, which have none |

**Why CUP-I002.** A Payload owns its keys, not its values.
`payload.get("items")` returns the live list, shared with every copy of the
Payload and with the caller's input, so appending to it changes all of them.
The conformance suite requires that this never happens
(`payload/nested-input-is-never-mutated`) and the runtime has no way to
refuse it. The fix is to copy, change the copy, and insert it.

**A write through the API is not flagged.** `insert`, `remove` and `merge`
change the Payload in place by design. These rules are about changes behind
the API.

**Why CUP-I004.** Only a Filter writes to the Payload, so every change to
the data is a step you can see in the pipeline. This rule is the guard: the
runtime does not check, so a write from a Tap, a Hook or a predicate that
gets past the linter does happen. A write to `payload.copy()` belongs to the
Tap, Hook or predicate that made the copy, and is not flagged. Suppress with `cup: allow-outside-write`.

**Why CUP-I005.** The rule covers the five primitives that a user writes: a
Filter, a Predicate, a Tap, a Hook and a named Pipeline. A class alone in its
file can be found by its name,
tested alone, and used again in another pipeline. The pipeline file is where
the parts come together. The first primitive in a file is accepted; each one
after it is reported. Plain classes and functions beside the primitive are
not reported. Test files (`test_*.py`, `conftest.py`, anything under a
`tests` directory) are not checked: a test often needs several small steps
side by side. Suppress with `cup: allow-shared-file`.

**Why CUP-I006 and CUP-I007.** A name that ends with its role tells what
the class is: `DiscountFilter`, `AuditTap`, `PrintStepsHook`,
`AtLeastPredicate`, `PricingPipeline`. The file name is the same words in
the standard style for a Python module, so one name gives the other. A
subclass of `Valve` can end with `Valve`. Test files are not checked.
Suppress with `cup: allow-name`.

**Why CUP-I008.** A project that uses codeupipe writes its logic as Filters,
Predicates, Taps, Hooks and Pipelines. Logic in a plain function or a plain
class works as well, so nothing else shows the mistake. Flagged, once each:
a function at module level, a class at module level that is not a primitive,
and the code at module level. Not flagged: a primitive, a function or a class
with no logic, a test file, and the guards `if __name__ == "__main__":` and
`if TYPE_CHECKING:`. Not seen: a comprehension, and `and` / `or`. For logic
that must be plain code (the edge to another program, the entry of a
program), say why: `# cup: allow-plain <reason>`.

**Warnings.** CUP-I008 and CUP-I009 are warnings. A warning is in the report
and is counted apart (`No invariant violations. 3 warnings.`). It does not
make the exit code 1. With `--strict`, a warning fails the run as a finding
does.

**Why CUP-I009.** A comment that allows nothing says that the code has an
exception that it does not have. Only a comment that starts with the marker
counts. A `cup: allow-anonymous` or `cup: allow-wiring` comment is for another
linter and is not looked at.

**Why CUP-I010.** The Pipeline reads `requires` and `ensures` from a step. A step
with `require` runs with no check and no message, so nothing else shows the
mistake. A name is flagged when its value has a Predicate, so a setting such as
`required = ("name", "email")` is not. A value that is a name from another file
cannot be read: only `require` and `ensure` are flagged then. Suppress with
`cup: allow-unchecked-contract`.

**Why CUP-I003.** A Filter's result and a Valve's decision must depend only
on the Payload. A step is never handed State, so the only way to read it is
to hold a pipeline or a State, and that makes the step's behaviour depend on
what ran before it, which the compiled form cannot reproduce. Taps and Hooks
only watch, so `observe` and Hook methods are not checked.

`self.state` is not flagged when it is the step's own attribute. `<x>.state`
is flagged when what follows is one of State's own members, or when the name
it hangs off says it is a pipeline. A pipeline held under a name that does
not contain "pipeline", read only through a member that is not State's own, is a known miss.

CUP-I001 and CUP-I002 are checked in methods named `call`, `observe` or `test` of any class; the payload
is the method's first parameter after `self`, and any name assigned from
`payload.insert(..)`, `.remove(..)`, `.merge(..)`.

Known limits:

- `name += [..]` on a local name is not flagged: that form is almost always a
  number or a string, and a list there would be a miss.
- A value passed to a helper function and changed there is not followed.
- `payload.to_dict()` is a top-level copy whose nested values are still
  shared; changes to those are not flagged.
- A name rebound in one branch is treated as rebound from then on.

Suppress an intentional one with a `cup: allow-mutation`, `cup: allow-outside-write`,
`cup: allow-shared-file` or
`cup: allow-state-read` comment on the line or alone on the line above.
