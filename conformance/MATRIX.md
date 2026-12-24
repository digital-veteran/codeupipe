<!-- Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe. -->
# Conformance matrix

A snapshot of `python conformance/run.py`. Regenerate with that command; the
live copy is `results/latest.md` (not committed). The command exits non-zero
if any target has a ❌.

**No target fails a case.** The three `run/` cases are about a sync `run`
beside `run_async`, so only `python:run` and `rust:run` play them; the
others show ➖. The targets are the Python dynamic run, async run and three
compiled forms, the TypeScript run and its compiled form, the Rust run, async
run and compiled form, and the Go run and its compiled form. `rust:static`,
`typescript:static` and `go:static` also show ➖ for what their compilers cannot express.

The fast modes (`python:static-steps`, `python:static-inline`) expose no State
or Hooks, so they pass those cases as ✅\*. `static-observe` (compile with
`observe=True`) and `typescript:static` (its `runObserved`) record both and
pass every other case outright, but for one:
the case that asks for `state` on the Pipeline object. A compiled form is a
function and has no such object. See
[docs/compile.md](../docs/compile.md).

| case | python:run | python:run_async | python:static-steps | python:static-inline | python:static-observe | typescript:run | typescript:static | rust:run | rust:run_async | rust:static | go:run | go:static |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `compiled-async/filter-waits-then-a-sync-filter-runs` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `compiled-async/failing-async-filter-stops-the-run` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `compiled-async/valve-around-an-async-filter-runs-when-true` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `compiled-async/valve-around-an-async-filter-skips-when-false` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `compiled-async/async-tap-failure-is-recorded-and-the-run-goes-on` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `compiled-async/async-hook-sees-each-step` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `compiled-async/async-hook-is-told-of-a-failing-async-step` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `compiled-async/nested-pipeline-with-an-async-step-runs-in-place` | ➖ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ➖ | ✅ | ✅ | ➖ | ➖ |
| `async/awaited-filter-keeps-the-order-and-the-output` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/awaited-tap-observes-without-changing-output` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/failing-awaited-tap-never-halts-the-run` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/failing-awaited-step-halts-the-run` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/valve-runs-an-awaited-filter-when-true` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/valve-skips-an-awaited-filter-when-false` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/awaited-predicate-admits-a-filter` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/awaited-predicate-refuses-a-filter` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/awaited-predicate-gates-an-awaited-filter` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/awaited-hooks-see-each-step` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/awaited-hooks-see-a-failing-step` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
| `async/nested-pipeline-with-an-awaited-step` | ➖ | ➖ | ✅* | ✅* | ✅ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ | ➖ |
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
| `payload/insert-adds-a-key` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/insert-overwrites` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/missing-key-reads-as-null` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/a-copied-key-keeps-its-type` | ✅ | ✅ | ✅* | ✅* | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/nested-input-is-never-mutated` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/json-value-types-round-trip` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/remove-drops-a-key` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/remove-of-a-missing-key-is-a-no-op` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/merge-right-side-wins` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/has-reports-presence-even-for-null` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/mutable-escape-hatch-sets-in-place` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/to-dict-gives-every-key-as-it-is-then` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/a-copy-is-separate` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/a-key-can-change-type` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `payload/merge-writes-values-of-several-types` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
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

- **python:run**: 44 pass, 0 pass*, 0 fail, 20 unsupported
- **python:run_async**: 49 pass, 0 pass*, 0 fail, 15 unsupported
- **python:static-steps**: 15 pass, 46 pass*, 0 fail, 3 unsupported
- **python:static-inline**: 15 pass, 46 pass*, 0 fail, 3 unsupported
- **python:static-observe**: 60 pass, 1 pass*, 0 fail, 3 unsupported
- **typescript:run**: 49 pass, 0 pass*, 0 fail, 15 unsupported
- **typescript:static**: 48 pass, 1 pass*, 0 fail, 15 unsupported
- **rust:run**: 44 pass, 0 pass*, 0 fail, 20 unsupported
- **rust:run_async**: 49 pass, 0 pass*, 0 fail, 15 unsupported
- **rust:static**: 48 pass, 0 pass*, 0 fail, 16 unsupported
- **go:run**: 41 pass, 0 pass*, 0 fail, 23 unsupported
- **go:static**: 40 pass, 0 pass*, 0 fail, 24 unsupported

✅* passed everything the target can observe; it does not expose State or Hooks (the fast mode). ➖ the target cannot express the case.
