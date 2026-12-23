# Roadmap (Digital Veteran fork)

Last updated: 2026-12-23. This file lives on `dev`.

## Goal

1. Parity across Python, TypeScript, Rust and Go.
2. Contracts in the spirit of Anthropic's Rattle.
3. Stretch: C++ support, and a UI for new users.

**Contract first:** `conformance/API.md` is the reference, not any one
language. A language differs from it only when it must, and the difference is
documented there.

**Parity:** each language we use has the same runtime behavior,
`codeupipe add`, a linter, and a compiler, each checked by shared tests.

## Where we are

| | Python | TypeScript | Rust | Go |
|---|---|---|---|---|
| Runtime (30 conformance cases) | yes | yes | yes, sync and async | yes |
| `codeupipe add` | yes | yes | yes | yes |
| Linter | yes | yes | yes | yes |
| Compiler | yes | yes | partial | **none** |
| State and Hooks in compiled code | yes | no | partial | n/a |
| Async steps in compiled code | no | yes | no | n/a |
| Compiler in conformance | yes | yes | **no** | n/a |

## Phase 0: housekeeping

- [x] CI runs on `dev` and passes
- [x] Change notices on modified files (Apache 2.0, section 4b)
- [x] `PipelineBuilder` in the Rust README (the builder was removed later)
- [x] Fix stale docs: `conformance/API.md` says Go has no linter; the Rust
      README says no compiler is planned
- [x] Confirm the definition of parity above

## Phase 1: parity

- [x] Rust: one `Pipeline` with `run` and `run_async`, as in the contract
- [ ] Conformance case: `run` refuses an async step (Python and Rust have
      their own tests; no shared case)
- [ ] Go compiler, with a conformance target (largest item)
- [ ] Rust compiler: conformance target (do this first, to measure the rest)
- [ ] Rust compiler: more data types (integers, lists, nested objects)
- [ ] Rust compiler: timings
- [ ] Rust compiler: async steps
- [ ] Rust runtime: async Hooks
- [ ] TypeScript compiler: State and Hooks
- [ ] Python compiler: async steps (or decide that parity does not need it)

Done when: every language passes the same cases, run and compiled.

## Phase 2: contracts

- [ ] Design: how a step states what it requires and guarantees
- [ ] Add it to `conformance/API.md`, with cases
- [ ] Check contracts at run time in one language, then the others
- [ ] Explore checking before run time (linter or compiler)

Run-time checks are not proofs. Rattle proves its guarantees; this would be a
first step in that direction.

## Stretch

- [ ] C++: runtime and conformance runner first, then `add`, linter, compiler
- [ ] UI to help new users adopt codeupipe

## Decisions

| Date | Decision |
|---|---|
| 2026-12-23 | Work stays in the fork; no pull requests to upstream for now |
| 2026-12-23 | ~~Async in Rust is a separate type, `AsyncPipeline`~~ (replaced) |
| 2026-12-23 | The contract is the reference, not any one language |
| 2026-12-23 | Rust has one `Pipeline` with `run` and `run_async`; `AsyncPipeline` and `PipelineBuilder` are removed |
| 2026-12-23 | Parity comes before contracts |
| 2026-12-23 | Parity includes a compiler for every language we use |
| 2026-12-23 | The Go compiler is next |
| 2026-12-23 | Branches are named `type/short-description`, not by phase |
