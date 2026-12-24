<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# Step contracts: the design

**Status: removed on 2026-12-24.** This was the design of `requires` and `ensures`, and of the
wiring check. Step contracts were built in all four languages, then removed: the trial that compared
contracts with guards showed little gain, and Rattle is not feasible across four languages. The rules are no
longer in [conformance/API.md](../conformance/API.md). This page is kept as the record of why the
design was made and what the trials measured. The decision is in [ROADMAP.md](../ROADMAP.md).

**Earlier status: done. Python, TypeScript, Rust and Go checked step contracts, live and
compiled.** The wiring check was for Python. What the trials
showed is below. It is Phase 2 of the [roadmap](../ROADMAP.md).

A step says what it needs and what it promises, and each run checks both.

```python
from codeupipe import KeyPredicate


class DiscountFilter:
    requires = (KeyPredicate("price", "number"),)
    ensures = (KeyPredicate("price", "number"), NotNegativePredicate("price"))

    def __init__(self, rate):
        self.rate = rate

    def call(self, payload):
        return payload.insert("price", round(payload.get("price") * (1 - self.rate), 2))
```

`requires` and `ensures` are lists of Predicates. A Predicate already asks a
yes-or-no question about the data, so there is no new primitive.

- **`requires` is false:** the step does not run. The caller or an earlier
  step gave it the wrong data.
- **`ensures` is false:** the step ran and broke its promise.

Both stop the run with an error that names the step and the condition.

## Where to put one

**Where data comes in.** That is where step contracts help most
([the second trial](#the-second-trial-where-contracts-help)):

- **The input of the pipeline:** `requires` on the Pipeline.
- **A step that brings data in** from a file, a database or a service: `ensures`
  on that step. The `requires` of the pipeline cannot see that data.

```python
class PricingPipeline(Pipeline):
    requires = (KeyPredicate("price", "number"), KeyPredicate("qty", "number"))
```

Write a `KeyPredicate` for each key that must be there. Add a Predicate of your
own where a value of the right type can still be wrong, such as a price of -5.

Put one on another step only where a wrong value costs much or is hard to
trace. On every step they mostly find what a good test finds.

## What it gives, and what it does not

1. **A fault shows where it starts.** Today `payload.get("price", 0)` turns a
   missing price into 0, and the wrong answer appears steps later.
2. **What a step needs is written on it**, and a run checks that it is true.
3. **The linter can check the wiring** before anything runs, when most steps
   have a step contract.

**It is not proof.** Rattle proves a contract for every input. These checks see
only the data of the runs that happen. A contract that is wrong or weak passes
and gives false confidence, and a contract says nothing about files, networks
or time.

## Decisions

### D1. The name

**The question.** This project already calls [conformance/API.md](../conformance/API.md)
"the contract", and its first principle is one name for one concept.

**Decided.** Say **step contract** for this feature, always with the
word "step". The code has only `requires`, `ensures` and `StepContractError`.

### D2. Where it is declared

**Recommendation.** On the step class, not in `add_filter`. The step then has
the same contract in every pipeline and in its own test, and `add_filter(f)`
does not change. **Step contracts are optional:** a step with neither runs with
no checks.

A condition about a setting (`self.key`) is set in `__init__`:
`self.requires = (KeyPredicate(key),)`.

### D3. Who can have one

| | `requires` | `ensures` |
|---|---|---|
| Filter, also in a Valve | yes | yes |
| Tap | yes | refused when added: a Tap does not write |
| Pipeline | yes: the input of the run | yes: its result |
| Predicate, Hook | no | no |

**Decided:** a Pipeline has one in version one, because the wiring check needs
its `requires`. A nested pipeline needs no rule of its own: its run checks its
contract.

### D4. When it is checked, and what a failure does

For a Filter: `before(step)`, `requires`, `call`, `ensures`, `after(step)`.

- **In a Valve**, the Predicate of the Valve is asked first. When it says no,
  the Filter does not run and its contract is not checked.
- **The conditions are asked in order**, and the first that is false stops the
  check.
- **A failure is a Filter failure.** Hooks get `on_error(step)`, then
  `on_error(pipeline)`. The step is not in `state.executed`. The run gives no
  result, and the caller's Payload is unchanged.
- **For a Tap**, a false `requires` is a Tap failure: `observe` is not called,
  the error is in `state.errors`, the Tap counts as executed, and the run
  goes on.
- **For a Pipeline**, `requires` is checked after `before(pipeline)` and
  `ensures` before `after(pipeline)`. A failure gives `on_error(pipeline)`.
- **A condition that raises** is a failure with that error, not a "no".

### D5. The error

`StepContractError`, with `step` (the label), `side` (`requires` or `ensures`)
and `condition`:

```
DiscountFilter requires KeyPredicate(price, number)
```

A condition of your own is shown by its class name, with `#2` for the second
of that class in the list. **The error never has the value**, because it goes to
logs and the data can be private.

### D6. One built-in Predicate

`KeyPredicate(key, type)`: the key is there and has that type. The types are
those of a Payload: `null`, `bool`, `number`, `string`, `list` and `map`. With
no type, the key is only there. `true` is not a number.

**The question.** Why does the library need one? A tool cannot read the code of
your Predicate and know which key it is about. It can read this one, and the
linter and the compilers need that.

It reads a Payload. A pipeline that carries a type of your own can use step
contracts with Predicates of its own.

There are no others in version one. `AtLeastPredicate` and the like stay in
your project.

**A trap.** A Predicate that reads with a default can pass when the key is
missing: `payload.get("price", 0) >= 0` is true with no price. Put a
`KeyPredicate` before it.

### D7. No optional keys

**Decided.** `requires` says what must be there, and a `KeyPredicate` is false
when the key is not there. There is no "optional". codeupipe already has a way
for each case:

| The case | What to write |
|---|---|
| The step works without the key | `payload.get("qty", 0)`, and no `requires` for it |
| The step runs only when the key is there | A Valve: `add_valve(KeyPredicate("qty", "number"), ShippingFilter())` |
| Later steps need a value | A Filter that writes the default and `ensures` it |

**What this gives up:** a key that can be missing and has the wrong type when it
is there is not found: a Valve that asks for the key with its type skips the Filter
and says nothing. A Predicate of your own can ask for that, and the wiring check
cannot read it.

### D8. No off switch in version one

**Decided.** A run always checks. A switch means that the tests check and production does
not, and then the first bad data that nobody tested passes. The measured cost
is small (below). Add a switch only if a real pipeline needs it.

### D9. Compiled code

**The rule of every compiler: code that compiles does what the pipeline does.**
So compiled code checks step contracts too. The compilers of Python
([docs/compile.md](compile.md), "Step contracts in compiled code"), TypeScript, Rust
and Go write the checks in all their forms. A step contract that a compiler cannot
read is refused.

### D10. Each language

| | How a step declares it |
|---|---|
| Python | Attributes `requires` and `ensures`, a tuple |
| TypeScript | Properties `requires` and `ensures`, an array |
| Rust | Methods `requires` and `ensures` of the trait, with a default that gives an empty list |
| Go | Methods `Requires()` and `Ensures()`, which a step can have or not. One that the Pipeline cannot read is refused when the step is added |

The Pipeline reads the lists **once, when the step is added**, and refuses a
list with something that is not a sync Predicate.

**A risk:** in Python, TypeScript and Go, a wrong spelling (`require`) is a
contract that is never checked. The linters of the three find it (`CUP-I010`). In
Rust it does not compile.

### D11. Left out of version one

- **Before and after** ("the price does not go up"). It needs a copy of the
  data at each step.
- **"Removes this key"** and **"changes only these keys"**. They would make the
  wiring check sharper.
- **Proof.** Rust has tools for it that could be tried later on compiled code.

## The wiring check

`python -m codeupipe_lint.wiring` ([its rules](../packages/codeupipe-lint/README.md#wiring-linter)) reads a named pipeline from the top. It starts with the keys that
the pipeline `requires`, adds the keys that each step `ensures`, and reports a
step that requires a key that nothing before it gives:

```
app/steps.py:12:1  CUP-W001 key-not-given  warning: MarkBulkFilter requires "qty", and nothing before that in app.pipelines:pricing is sure to give it.
```

- **It follows only a pipeline that declares `requires`.** Without that, any
  key can come from the caller, and the report says that the pipeline is not checked.
- **The keys that a Filter in a Valve ensures do not count** for later steps,
  because it can be skipped.
- **A Filter in a Valve has the key that the Valve asks for**, when the Valve has
  a `KeyPredicate`. Later steps do not.
- **It is a warning.** A step with no contract can also write the key. And a
  step can remove a key, which a contract cannot say yet, so no warning is not
  a promise.

## What it costs

**In speed.** Measured on the Python runtime, 10 Filters, on one Windows PC. "Checked" is one `requires` and one `ensures`, each a
`KeyPredicate`, on every step:

| µs for a run | Without the feature | With it, no step has a contract | Checked |
|---|---|---|---|
| Steps that only add 1 | 1.41 | 1.54 | 3.91 |
| Steps with a little work | 5.42 | 5.62 | 8.09 |

So about 0.12 µs for each check, and about 0.01 to 0.02 µs for each step that
has none. Compiled Python takes about 0.04 µs for each
check. It makes a run of trivial steps almost three times as long, and hardly shows
in a step of real work.

The same 10 trivial Filters in the other languages, on the same PC. A step with
no contract costs too little to measure in Rust and Go:

| µs for a run | No step has a contract | Checked |
|---|---|---|
| TypeScript | 0.37 | 0.64 |
| Compiled TypeScript | 0.17 | 0.21 |
| Rust | 0.21 | 0.30 |
| Compiled Rust | 0.0010 | 0.0011 |
| Go | 0.40 | 0.54 |
| Compiled Go | 0.0014 | 0.015 |

**For the developer.** Four or five conditions for the input of a small pipeline. On
every step, one or two lines for each, and one more thing to
learn. It must stay out of the first example in the README.

**For this project.** Four runtimes and four compilers to change and keep the
same, and a linter rule in Python, TypeScript and Go.

## The conformance cases

The rules go in `conformance/API.md`, and each has a case:

| Case | Expects |
|---|---|
| `requires` is true, `ensures` is true | The output, as without them |
| `requires` is false | The error, and the step did not run |
| `ensures` is false | The error, the step is not in `executed`, the input is unchanged |
| The second of two conditions is false | The error names the second |
| A Valve that skips a Filter with a false `requires` | The output, and `skipped` |
| A Tap with a false `requires` | The output, `errors`, and nothing in the Tap log |
| Hooks, for each side | The order of D4 |
| A pipeline with a false `requires`, and with a false `ensures` | `on_error(pipeline)` only |
| A nested pipeline with a false `requires` | The outer run stops at that step |
| `KeyPredicate` for each type, with `null` and `true` | As D6 |

A target that does not have step contracts yet shows ➖.

## The order

| Phase | What | Done when |
|---|---|---|
| 1 | **Done.** The rules and cases. Python: the runtime | The cases pass on `python:run` and `python:run_async` |
| 2 | **Done.** Try it: the pricing example and one larger pipeline, with and without, and a rough wiring check | You decide: go on, change the design, or stop |
| 3 | **Done.** Python: the compiler, and the linter (the wiring, and the spelling) | The compiled targets pass, and the linter finds a wrong pipeline |
| 4 | **Done.** TypeScript: the runtime, the compiler and the spelling rule | `typescript:run` and `typescript:static` pass the cases |
| 5 | **Done.** Rust: the runtime and the compiler | `rust:run`, `rust:run_async` and `rust:static` pass the cases that Rust can express |
| 6 | **Done.** Go: the runtime, the compiler and the spelling rule | `go:run` and `go:static` pass the cases that Go can express |

**Phase 2 could end it.** It looked at three things: did a contract find a mistake that
a test did not, how many lines did it add, and would a new user understand the
error with no help? It is much cheaper to change the design in one language
than in four.

## The first trial: planted faults

Two pipelines, in Python: the pricing example, and the invariant linter of this
repository (12 steps). The step contracts were put on copies. The linter's own
code does not have them.

**Nine faults were put in the linter pipeline**, one at a time:

| Fault | With no step contracts | Step contracts | Wiring check |
|---|---|---|---|
| The parse step is left out | "0 findings", exit 0 | found | found |
| The parse step writes `tree`, not `trees` | "0 findings", exit 0 | found | no |
| The caller writes `path`, not `paths` | "0 findings", exit 0 | found | no |
| The parse step comes after an analysis | findings are missing | found | found |
| The suppressions step is left out | findings are wrong | found | found |
| The caller gives one path as text | scans the whole drive | found | no |
| `files` is a list, not a map | `AttributeError` in the next step | found, at the step that wrote it | no |
| The suppressions step comes first | findings are wrong | **not found** | no |
| A step throws earlier findings away | findings are missing | **not found** | no |

- **Step contracts found 7 of 9.** The other two write the right keys with the
  right types and the wrong content.
- **The tests of the linter found all nine.** So here step contracts found
  nothing that the tests did not. They say which step is at fault, where
  the tests only say that the result is wrong, and they work on data that no test has.
- **The wiring check found 3, with nothing run**: the faults in the order of the
  steps. It believes what a step says that it ensures.

**In the pricing example**, an order with no price gives a price of 0.0 and no
error. With step contracts it is refused. A price of -5 passes both: a type is
not a range. An order with no `qty` passes: only the Valve reads `qty`, so no step
requires it.

**The cost.** 38 lines for the 12 steps and their pipeline, most of them
`requires` and `ensures` lines that repeat what the docstring says. The
pricing run went from 0.84 to 1.4 µs.

**What it showed about the design:** the same conditions are written again and
again. Seven steps of the linter have the same `requires`.

## The second trial: where contracts help

The first trial had two weak points: its pipeline has very good tests, and most of its
faults were in the code. The second one has three pipelines of 6 or 7 steps (an
order, a sensor and a sign-up), and fixed rules made the faults, not a person. Each ran in two
styles, `get("price", 0)` and `get("price")`. A range below is the two styles.

**Bad data:** each key in turn is missing, null, of another type, or out of
range. This is how often a bad value in a key that must be there gave an output
and no error, of 186:

| | Wrong output, no error | Conditions, in the three pipelines |
|---|---|---|
| No step contracts | 47 to 51% | 0 |
| `KeyPredicate`s on the input of the pipeline | 16% | 12 |
| The same, and Predicates for the range | 2% | 23 |
| `KeyPredicate`s on the input and every step | 16% | 64 |
| All of them on the input and every step | 1% | 90 |

- **The error names the key** in 99% of the stops with `KeyPredicate`s, and never
  in those of a run with no step contracts.
- **No valid run was refused**, of 1,800.
- **When a step in the middle loads the data**, `requires` on the input changes
  nothing, and `ensures` on that step gives the same 16% and 2%.

**Faults in the code:** 197 changes to one place, such as another key, another operator or a
step left out.

- **One test that compares the whole output found 87 to 88%.** Of the 24 to 26 that
  it did not find, step contracts on every step stopped 4 or 5, and a crash
  stopped 3 or 4 with no step contracts.
- **One test that compares only the last value** missed 48 to 56. With step contracts
  on every step, the same test found 16 to 21 of those. Many of them do not change the last value.
- **A stop was at the step with the fault** in 95 to 96% of the cases, and in 12 to 41%
  with no step contracts.

**The limits.** The person who wrote the pipelines also wrote the rules for good data and the Predicates
for the range, so 1% and 2% are the best case. A wrong type in a key that can be
missing was never found (D7). Faults made by rules are not those that people
make.

## To decide

The wiring linter can stay in Python only until there is a need for it, because
it needs a step contract on most steps.
