<!-- Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe. -->
# Conformance matrix

A snapshot of `python conformance/run.py`. Regenerate with that command; the
live copy is `results/latest.md` (not committed). The command exits non-zero
if any target has a ❌.

**Every target passes every case that it can express.** The targets
are the Python dynamic run, async run and three compiled forms, the
TypeScript run and its compiled form, the Rust run, async run and compiled
form, and the Go run and its compiled form. Three cases (`run/refuses-…`) are about a sync `run`
that refuses async work: only `python:run` and `rust:run` have one, so the
others show ➖.
Nine more (`async/…`) have an async step or an async Hook, and need a run
that waits.

The fast modes (`python:static-steps`, `python:static-inline`) expose no State
or Hooks, so they pass those cases as ✅\*. `static-observe` (compile with
`observe=True`), `typescript:static` (`runObserved`), `rust:static`
(`run_observed`) and `go:static` (`RunObserved`) record both and pass every other case outright, but for one:
the case that asks for `state` on the Pipeline object. A compiled form is a
function and has no such object. See
[docs/compile.md](../docs/compile.md).

| case | python:run | python:run_async | python:static-steps | python:static-inline | python:static-observe | typescript:run | typescript:static | rust:run | rust:run_async | rust:static | go:run | go:static |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `async/filter-waits-then-a-sync-filter-runs` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/failing-async-filter-stops-the-run` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/valve-around-an-async-filter-runs-when-true` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/valve-around-an-async-filter-skips-when-false` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/async-tap-failure-is-recorded-and-the-run-goes-on` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/async-hook-sees-each-step` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/async-hook-is-told-of-a-failing-async-step` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/nested-pipeline-with-an-async-step-runs-in-place` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/async-tap-observes-without-changing-output` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `hook/lifecycle-on-success` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `hook/on-error-when-a-filter-fails` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `hook/not-notified-of-a-tap-failure` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `hook/on-error-names-a-failing-valve` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `key-predicate/knows-each-type` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `key-predicate/true-is-not-a-number` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `key-predicate/one-is-not-a-bool` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `key-predicate/null-is-not-a-string` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `key-predicate/a-list-is-not-a-map` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `key-predicate/null-is-not-an-absent-key` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `key-predicate/with-no-type-the-key-is-only-there` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/insert-adds-a-key` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/insert-overwrites` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/missing-key-reads-as-null` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/nested-input-is-never-mutated` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/json-value-types-round-trip` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/remove-drops-a-key` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/remove-of-a-missing-key-is-a-no-op` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/merge-right-side-wins` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/has-reports-presence-even-for-null` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/mutable-escape-hatch-sets-in-place` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/a-copied-key-keeps-its-type` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/a-key-can-change-type` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/merge-writes-values-of-several-types` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/to-dict-gives-every-key-as-it-is-then` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/a-copy-is-separate` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `pipeline/empty-returns-input` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `pipeline/steps-run-in-order` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `pipeline/filter-error-halts-the-run` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `pipeline/nested-pipeline-is-a-step` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `run/refuses-an-async-step-before-any-step-runs` | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ✅ | ➖ | ➖ | ➖ | ➖ |
| `run/refuses-an-async-step-in-a-nested-pipeline` | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ✅ | ➖ | ➖ | ➖ | ➖ |
| `run/refuses-an-async-hook-before-any-step-runs` | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ✅ | ➖ | ➖ | ➖ | ➖ |
| `state/the-caller-gives-the-state-of-a-run` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `state/a-run-that-starts-inside-another-run-has-its-own-state` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `state/with-no-state-from-the-caller-the-pipeline-has-the-state-of-the-run-that-started-last` | ✅ | ✅ | ✅* | ✅* | ✅* | ✅ | ✅* | ✅ | ✅ | ➖ | ✅ | ➖ |
| `tap/observes-without-changing-output` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `tap/failure-never-halts-the-pipeline` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `tap/failure-does-not-stop-later-taps` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `tap/sees-payload-after-a-skipped-valve` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `valve/runs-when-predicate-true` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `valve/skips-when-predicate-false` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `valve/missing-key-is-falsy` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `valve/sees-upstream-changes` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `valve/independent-gates` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |

- **python:run**: 45 pass, 0 pass*, 0 fail, 9 unsupported
- **python:run_async**: 51 pass, 0 pass*, 0 fail, 3 unsupported
- **python:static-steps**: 15 pass, 36 pass*, 0 fail, 3 unsupported
- **python:static-inline**: 15 pass, 36 pass*, 0 fail, 3 unsupported
- **python:static-observe**: 50 pass, 1 pass*, 0 fail, 3 unsupported
- **typescript:run**: 51 pass, 0 pass*, 0 fail, 3 unsupported
- **typescript:static**: 50 pass, 1 pass*, 0 fail, 3 unsupported
- **rust:run**: 45 pass, 0 pass*, 0 fail, 9 unsupported
- **rust:run_async**: 51 pass, 0 pass*, 0 fail, 3 unsupported
- **rust:static**: 50 pass, 0 pass*, 0 fail, 4 unsupported
- **go:run**: 42 pass, 0 pass*, 0 fail, 12 unsupported
- **go:static**: 41 pass, 0 pass*, 0 fail, 13 unsupported

✅* passed everything the target can observe; it does not expose State or Hooks (the fast mode). ➖ the target cannot express the case.
