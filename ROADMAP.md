# Roadmap (Digital Veteran fork)

Last updated: 2026-12-30. This file lives on `dev`.

## Goal

1. Parity across the languages of the table below.
2. Stretch: a UI for new users.

**Contract first:** `conformance/API.md` is the reference, not any one
language. A language differs from it only when it must, and the difference is
documented there.

**Parity:** each language we use has the same runtime behavior,
`codeupipe add`, a linter, and a compiler, each checked by shared tests. The
pricing example of each language runs, compiles, and prints the same compiled. The
shared cases and CI check this.

## Where we are

| Language | Runtime (conformance cases) | `codeupipe add` | Linter | Compiler | State and Hooks in compiled code | Async steps in compiled code | Compiled `to_dict`, `merge`, `copy` | The compiled pricing example prints what the live one does |
|---|---|---|---|---|---|---|---|---|
| Python | yes | yes | yes | yes | yes | yes | yes | yes |
| TypeScript | yes | yes | yes | yes | yes | yes | yes | yes |
| Kotlin | yes, sync and async | yes | yes | yes | yes | yes | yes | yes |
| Rust | yes, sync and async | yes | yes | yes | yes | yes | yes | yes |
| Swift | yes, sync and async | yes | yes | yes | yes | yes | yes | yes |
| Go | yes | yes | yes | yes | yes | not needed | yes | yes |
| C++ | yes | yes | yes | yes | yes | not needed | yes | yes |

## Phase 0: housekeeping

- [x] CI runs on `dev` and passes
- [x] Change notices on modified files (Apache 2.0, section 4b)
- [x] The docs describe the linters and compilers that exist
- [x] Confirm the definition of parity above

## Phase 1: parity

Python is the yardstick in practice; `conformance/API.md` is the reference.
In this order:

**Done**

- [x] Rust: one `Pipeline` with `run` and `run_async`, as in the contract
- [x] Conformance cases: `run` refuses an async step, also in a nested
      pipeline (Python and Rust)

**Payload operations in compiled code**

- [x] Rust and Go: `to_dict`, `merge` and `copy`
- [x] Rust: a key with two types
- [x] TypeScript: `copy`
- [x] Shared cases that use them
- [x] CI compiles each pricing example and compares what it prints

**1. Rust**

- [x] Compiler conformance target, `rust:static`
- [x] Compiler: more data types (integers, lists, nested objects, and the
      type of a key from `has` or from another key)
- [x] Compiler: State and Hooks complete
- [x] Compiler: timings
- [x] Runtime: async Hooks

**2. Go**

- [x] Compiler, with its conformance target, `go:static`

**3. TypeScript**

- [x] Compiler: State and Hooks

Done when: the pricing example of every language compiles, and every language
passes every shared case, run and compiled, but for these:

- The three `run/` cases are about a sync `run` that refuses async work. Only
  Python and Rust have one, and compiled code has none.
- The case that asks a Pipeline object for its last State. Compiled code is a
  function and has no such object.

## Phase 2: contracts (removed 2026-12-24)

Step contracts were built, then removed from all four languages. The trial that
compared contracts with guards showed little gain, and Rattle is not feasible across
four languages. The checkboxes are the history.

- [x] Design: how a step states what it requires and guarantees:
      `docs/contracts-plan.md` (removed with the contracts, in the Git history)
- [x] Add it to `conformance/API.md`, with cases
- [x] Check contracts at run time in Python, and try them on two pipelines
- [x] Decide from the trial: go on
- [x] Python: compiled code checks them, and the linter finds a misspelled one
- [x] Explore checking before run time: the wiring linter, in Python
- [x] Measure where they help: the second trial, in the same document
- [x] TypeScript: the runtime, the compiler and the spelling rule
- [x] Rust: the runtime and the compiler
- [x] Go: the runtime, the compiler and the spelling rule


## Stretch

- [ ] UI to help new users adopt codeupipe

## Decisions

| Date | Decision |
|---|---|
| 2026-12-23 | Work stays in the fork; no pull requests to upstream for now. The series for upstream is rehearsed in the fork, one pull request for each topic |
| 2026-12-23 | ~~Async in Rust is a separate type, `AsyncPipeline`~~ (replaced) |
| 2026-12-23 | The contract is the reference, not any one language |
| 2026-12-23 | Rust has one `Pipeline` with `run` and `run_async`; `AsyncPipeline` and `PipelineBuilder` are removed |
| 2026-12-23 | Parity comes before contracts |
| 2026-12-23 | Parity includes a compiler for every language we use |
| 2026-12-23 | ~~The Go compiler is next~~ (replaced) |
| 2026-12-23 | Branches are named `type/short-description`, not by phase |
| 2026-12-23 | Rust parity work comes before the Go compiler |
| 2026-12-23 | ~~Async steps in compiled code are not needed for parity~~ (replaced) |
| 2026-12-24 | Step contracts (`requires` and `ensures`) are removed from all four languages, with their compilers, linters, conformance cases and the wiring linter. Predicates and Valves stay |
| 2026-12-23 | ~~A key used as two types compiles to `any` in Go (Rust refuses it)~~ (replaced) |
| 2026-12-23 | A key used as two types holds any value in compiled Go and Rust |
| 2026-12-23 | A compiler is done only when its language's example compiles |
| 2026-12-23 | A fix for an example works generally and comes with a shared conformance case; no special cases for the example |
| 2026-12-24 | Python and Rust compile async steps, as TypeScript does. Go does not need them |
| 2026-12-29 | A new language brings its own files (`conformance/languages/`), so that the branches of two languages do not change the same lines |
| 2026-12-29 | A Predicate is never async, in every language: `add_valve` refuses one in Python and TypeScript, and the types refuse it in the others |
