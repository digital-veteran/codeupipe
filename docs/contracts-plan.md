<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# Step contracts: the design

**Status: a draft to review.** Nothing in it is built. It is Phase 2 of the
[roadmap](../ROADMAP.md).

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

## What it gives, and what it does not

1. **A fault shows where it starts.** Today `payload.get("price", 0)` turns a
   missing price into 0, and the wrong answer appears steps later.
2. **What a step needs is written on it**, and a run checks that it is true.
3. **The linter can check the wiring** before anything runs (phase 3).

**It is not proof.** Rattle proves a contract for every input. These checks see
only the data of the runs that happen. A contract that is wrong or weak passes
and gives false confidence, and a contract says nothing about files, networks
or time.

## Decisions

### D1. The name

**The question.** This project already calls [conformance/API.md](../conformance/API.md)
"the contract", and its first principle is one name for one concept.

**Recommendation.** Say **step contract** for this feature, always with the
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

A nested pipeline needs no rule of its own: its run checks its contract.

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

### D7. No off switch in version one

A run always checks. A switch means that the tests check and production does
not, and then the first bad data that nobody tested passes. The measured cost
is small (below). Add a switch only if a real pipeline needs it.

### D8. Compiled code

**The rule of every compiler: code that compiles does what the pipeline does.**
So compiled code checks step contracts too, in both of its forms.

**Until a compiler supports them, it must refuse a step that has one.** Today
the Python compiler does not: a step with `requires` compiles, and the check is
gone with no message. That refusal is part of phase 1, before anything else
ships.

### D9. Each language

| | How a step declares it |
|---|---|
| Python | Attributes `requires` and `ensures`, a tuple |
| TypeScript | Properties `requires` and `ensures`, an array |
| Rust | Methods of `Filter` with a default that gives an empty list, so today's steps compile |
| Go | Methods `Requires()` and `Ensures()`, which a step can have or not |

The Pipeline reads the lists **once, when the step is added**, and refuses a
list with something that is not a sync Predicate.

**A risk:** in Python, TypeScript and Go, a wrong spelling (`require`) is a
contract that is never checked. The linter must find it.

### D10. Left out of version one

- **Before and after** ("the price does not go up"). It needs a copy of the
  data at each step.
- **"Removes this key"** and **"changes only these keys"**. They would make the
  wiring check sharper.
- **Proof.** Rust has tools for it that could be tried later on compiled code.

## The wiring check

The linter reads a named pipeline from the top. It starts with the keys that
the pipeline `requires`, adds the keys that each step `ensures`, and reports a
step that requires a key that nothing before it gives:

```
MarkBulkFilter requires "qty". No earlier step ensures it, and PricingPipeline does not require it.
```

- **It runs only for a pipeline that declares `requires`.** Without that, any
  key can come from the caller.
- **The keys of a Filter in a Valve do not count**, because it can be skipped.
- **It is a warning.** A step with no contract can also write the key. And a
  step can remove a key, which a contract cannot say yet, so no warning is not
  a promise.

## What it costs

**In speed.** Measured with a changed copy of the Python `run`, 10 Filters, on
one Windows PC. "Checked" is one `requires` and one `ensures`, each a
`KeyPredicate`, on every step:

| µs for a run | Without the feature | With it, no step has a contract | Checked |
|---|---|---|---|
| Steps that only add 1 | 1.40 | 1.53 | 2.99 |
| Steps with a little work | 5.46 | 5.65 | 7.09 |

So about 0.08 µs for each check, and about 0.01 to 0.02 µs for each step that
has none. It doubles a run of trivial steps and hardly shows in a step of real
work. The other languages are not measured. Compiled Rust and Go will feel it
most in proportion, since a whole run there takes nanoseconds.

**For the developer.** One or two lines for a step, and one more thing to
learn. It must stay out of the first example in the README.

**For this project.** Four runtimes, four compilers and four linters to change
and keep the same.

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
| 1 | The rules and cases. Python: the runtime, and a compiler that refuses | The cases pass on `python:run` and `python:run_async`, and no compiler drops a contract |
| 2 | **Try it.** The pricing example and one larger pipeline, with and without | You decide: go on, change the design, or stop |
| 3 | Python: the compiler, and the linter (the wiring and the spelling) | The compiled targets pass, and the linter finds a wrong pipeline |
| 4 | TypeScript, Rust, Go: the runtime, the compiler and the linter of each | Every target passes |

**Phase 2 can end it.** Look at three things: did a contract find a mistake that
a test did not, how many lines did it add, and would a new user understand the
error with no help? It is much cheaper to change the design in one language
than in four.

## To decide

1. **D1:** is "step contract" the right name?
2. **D7:** is it right to have no off switch in version one?
3. **D3:** should a Pipeline have a contract in version one? The wiring check
   needs its `requires`.
