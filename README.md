# codeupipe

codeupipe is a library for writing a program as a pipeline of small steps.
It is for Python and for TypeScript.

There are eight primitives. Each one does one thing.

| Primitive | What it does | Who writes it |
|---|---|---|
| **Payload** | Carries the data | The library |
| **Filter** | Changes the data | You |
| **Predicate** | Asks a yes-or-no question about the data | You |
| **Valve** | Joins a Predicate to a Filter: the Filter runs when the answer is yes | The library. You add one with `add_valve(predicate, filter)` |
| **Tap** | Reads the data as it goes by | You |
| **Hook** | Is called before and after each step | You |
| **State** | Records which steps ran | The library |
| **Pipeline** | Runs the steps in order | You |

If you know Unix, these are close to things you know.

| codeupipe | Unix |
|---|---|
| Pipeline | A pipeline. A codeupipe pipeline sends one Payload through its steps, one step after another |
| Filter | A filter, such as `sort` or `tr` |
| Predicate | `test`: it gives true or false and changes nothing |
| Valve | The `&&` in `test condition && command`, or a `sed` command with an address |
| Tap | `tee` |
| Hook | A git hook: code that runs before and after a step |
| State | `$?` and `PIPESTATUS` |

This repository has twenty-seven packages.

| Package | Contents | Reference |
|---|---|---|
| `codeupipe` | The eight primitives. A compile command that writes a pipeline as plain Python with no import of codeupipe. A config file reader. No dependencies | [conformance/API.md](conformance/API.md), [docs/compile.md](docs/compile.md), [docs/config.md](docs/config.md) |
| `codeupipe-lint` | Two linters for pipeline code. Depends on `codeupipe` only | [packages/codeupipe-lint/README.md](packages/codeupipe-lint/README.md) |
| `codeupipe` for TypeScript | The eight primitives. No dependencies | [packages/codeupipe-ts/README.md](packages/codeupipe-ts/README.md) |
| `codeupipe-lint` for TypeScript | A linter for pipeline code in TypeScript | [packages/codeupipe-lint-ts/README.md](packages/codeupipe-lint-ts/README.md) |
| `codeupipe-compile` for TypeScript | Writes a pipeline as plain TypeScript with no import of codeupipe | [packages/codeupipe-compile-ts/README.md](packages/codeupipe-compile-ts/README.md) |
| `codeupipe` for Rust | The primitives, 0.1.0. No dependencies | [packages/codeupipe-rs/README.md](packages/codeupipe-rs/README.md) |
| `codeupipe-lint` for Rust | A linter for pipeline code in Rust, for the rules that the compiler does not check | [packages/codeupipe-lint-rs/README.md](packages/codeupipe-lint-rs/README.md) |
| `codeupipe-compile` for Rust | Writes a pipeline as plain Rust: a struct and functions, with no codeupipe | [packages/codeupipe-compile-rs/README.md](packages/codeupipe-compile-rs/README.md) |
| `codeupipe` for Go | The eight primitives, 0.1.0. No dependencies | [packages/codeupipe-go/README.md](packages/codeupipe-go/README.md) |
| `codeupipe-lint` for Go | A linter for pipeline code in Go, for the rules that the compiler does not check. No dependencies | [packages/codeupipe-lint-go/README.md](packages/codeupipe-lint-go/README.md) |
| `codeupipe-compile` for Go | Writes a pipeline as plain Go: a struct and functions, with no codeupipe. No dependencies | [packages/codeupipe-compile-go/README.md](packages/codeupipe-compile-go/README.md) |
| `codeupipe` for C++ | The eight primitives, 0.1.0, for C++20. Headers only. No dependencies | [packages/codeupipe-cpp/README.md](packages/codeupipe-cpp/README.md) |
| `codeupipe-lint` for C++ | A linter for pipeline code in C++, for the rules that the compiler does not check. No dependencies | [packages/codeupipe-lint-cpp/README.md](packages/codeupipe-lint-cpp/README.md) |
| `codeupipe-compile` for C++ | Writes a pipeline as plain C++: a struct and the classes of the steps, with no codeupipe. No dependencies | [packages/codeupipe-compile-cpp/README.md](packages/codeupipe-compile-cpp/README.md) |
| `codeupipe` for Kotlin | The eight primitives, 0.1.0, for the JVM. Sync and async. No dependencies | [packages/codeupipe-kt/README.md](packages/codeupipe-kt/README.md) |
| `codeupipe-lint` for Kotlin | A linter for pipeline code in Kotlin, for the rules that the compiler does not check. No dependencies | [packages/codeupipe-lint-kt/README.md](packages/codeupipe-lint-kt/README.md) |
| `codeupipe-compile` for Kotlin | Writes a pipeline as plain Kotlin: a data class and the classes of the steps, with no codeupipe. No dependencies | [packages/codeupipe-compile-kt/README.md](packages/codeupipe-compile-kt/README.md) |
| `codeupipe` for Swift | The eight primitives, 0.1.0, for Swift 6. Sync and async. No dependencies | [packages/codeupipe-swift/README.md](packages/codeupipe-swift/README.md) |
| `codeupipe-lint` for Swift | A linter for pipeline code in Swift, for the rules that the compiler does not check. No dependencies | [packages/codeupipe-lint-swift/README.md](packages/codeupipe-lint-swift/README.md) |
| `codeupipe-compile` for Swift | Writes a pipeline as plain Swift: a struct and the types of the steps, with no codeupipe. No dependencies | [packages/codeupipe-compile-swift/README.md](packages/codeupipe-compile-swift/README.md) |
| `codeupipe-add` for Python, TypeScript, Rust, Go, C++, Kotlin and Swift | `codeupipe add`: makes the files of a component, ready for the linter and a first failing test | [conformance/ADD.md](conformance/ADD.md) |

## Install

Python 3.9 or later. No dependencies.

| Version | State | Install |
|---|---|---|
| 1.0.0 | Stable. On PyPI | `pip install codeupipe` |
| 2.0.0b1 | Beta. The `main` branch of this repository. Not on PyPI yet | From this repository, see below |

This README describes version 2, the beta. A beta can change in a way that
is not compatible, from one beta to the next. `pip install codeupipe` does
not install a beta: pip installs one only when you ask for it, with
`pip install --pre codeupipe` or with the exact version.

Until the beta is on PyPI, install it from this repository:

```bash
pip install "codeupipe @ git+https://github.com/orchestrate-solutions/codeupipe@main#subdirectory=packages/codeupipe"
pip install "codeupipe-lint @ git+https://github.com/orchestrate-solutions/codeupipe@main#subdirectory=packages/codeupipe-lint"
```

`codeupipe-lint` 1.0.0 is not on PyPI. Install it from the tag `v1.0.0`:

```bash
pip install "codeupipe-lint @ git+https://github.com/orchestrate-solutions/codeupipe@v1.0.0#subdirectory=packages/codeupipe-lint"
```

Version 1.0.0 is not compatible with `codeupipe` 0.10.0. It is a new
library with the same name.

### Changes from 1.0.0 to 2.0.0b1

These changes are not compatible with 1.0.0.

- **A step is reported by a label, the name of its class.** State and Hooks
  give `DiscountFilter`, where 1.0.0 gave the full path
  `examples.pricing.discount_filter.DiscountFilter`.
- **Removed:** `AnonymousStep`, `Pipeline.identities` (use
  `Pipeline.labels`), `Pipeline.step_sites`, and lint rule CUP-A006.
- **`codeupipe.lower` is now `codeupipe.compile`.** The command is
  `python -m codeupipe.compile`.

The TypeScript packages are new. They are version `0.1.0`. A version below
1.0 is not stable yet, and a new version can change in a way that is not
compatible. They are not on npm yet:
[packages/codeupipe-ts/README.md](packages/codeupipe-ts/README.md) says how to
install them from this repository.

The Rust crate is new too, version `0.1.0` on the same terms. It is not on
crates.io yet:
[packages/codeupipe-rs/README.md](packages/codeupipe-rs/README.md) says how to
use it from this repository.

The Go package is new too, version `0.1.0` on the same terms. No version is
tagged yet:
[packages/codeupipe-go/README.md](packages/codeupipe-go/README.md) says how to
use it from the `main` branch.

The C++ package is new too, version `0.1.0` on the same terms:
[packages/codeupipe-cpp/README.md](packages/codeupipe-cpp/README.md) says how to
use it with CMake.

The Kotlin package is new too, version `0.1.0` on the same terms. It is not on
Maven Central yet:
[packages/codeupipe-kt/README.md](packages/codeupipe-kt/README.md) says how to
use it with Gradle.

The Swift package is new too, version `0.1.0` on the same terms:
[packages/codeupipe-swift/README.md](packages/codeupipe-swift/README.md) says how
to use it with SwiftPM.

## Example

[examples/pricing/](examples/pricing/) has one class in each file. The
pipeline file imports them and adds them.

```
examples/pricing/
  discount_filter.py      Filter
  mark_bulk_filter.py     Filter
  at_least_predicate.py   Predicate
  audit_tap.py            Tap
  print_steps_hook.py     Hook
  pricing_pipeline.py     Pipeline
```

A class name ends with its role. The file name is the class name in
snake_case.

```python
# discount_filter.py
class DiscountFilter:
    def __init__(self, rate):
        self.rate = rate

    def call(self, payload):
        return payload.insert("price", round(payload.get("price", 0) * (1 - self.rate), 2))
```

```python
# at_least_predicate.py
class AtLeastPredicate:
    def __init__(self, key, minimum):
        self.key = key
        self.minimum = minimum

    def test(self, payload):
        return payload.get(self.key, 0) >= self.minimum
```

```python
# pricing_pipeline.py
from codeupipe import Pipeline

from .at_least_predicate import AtLeastPredicate
from .audit_tap import AuditTap
from .discount_filter import DiscountFilter
from .mark_bulk_filter import MarkBulkFilter


class PricingPipeline(Pipeline):
    def __init__(self):
        super().__init__()
        self.add_filter(DiscountFilter(0.1))
        # MarkBulkFilter runs only when the predicate is true.
        self.add_valve(AtLeastPredicate("qty", 10), MarkBulkFilter())
        # A Tap only reads. If it fails, State records the error and the run goes on.
        self.add_tap(AuditTap())
```

```python
from codeupipe import Payload

PricingPipeline().run(Payload({"price": 100.0, "qty": 12})).to_dict()
# {'price': 90.0, 'qty': 12, 'bulk': True}
```

A Valve is made in the pipeline file: `add_valve(predicate, filter)`. It
joins a Predicate to a Filter. The Filter runs only when
`predicate.test(payload)` is true. There is no Valve file.

A step is a class. State and Hooks report each step by the name of its
class, for example `DiscountFilter`. A lambda is refused, because it does not
have the method of a step.

```bash
python -m examples.pricing
```

This command runs the pipeline with a Hook and prints its State.

## Install for development

Run these commands from the repository root.

```bash
python3 -m venv .venv && . .venv/bin/activate
python -m pip install --upgrade pip
python -m pip install -e packages/codeupipe -e packages/codeupipe-lint -r requirements-dev.txt
```

An editable install needs pip 21.3 or later.

## Commands

| Command | What it does |
|---|---|
| `python -m pytest tests -q` | Runs the tests |
| `python conformance/run.py` | Runs the 54 conformance cases against the Python dynamic run and the three compiled forms, and against the TypeScript targets that the machine can run |
| `python -m codeupipe_lint.anonymous_steps` | Runs the anonymous-step linter. Paths come from `cup.config.json` |
| `python -m codeupipe_lint.invariants` | Runs the invariant linter. Paths come from `cup.config.json` |
| `python -m codeupipe.compile examples.pricing.pricing_pipeline:PricingPipeline --out build/pricing` | Compiles the example to `build/pricing/src/steps/` |
| `python conformance/examples.py` | Compiles the pricing example of each language and compares what it prints with the live one |
| `python conformance/bench.py` | Measures every target on the benchmark scenarios. It reports numbers and judges nothing |
| `python -m scorecard.differential` | Compares the compiled code with the dynamic run on random pipelines |

## Layout

| Path | Contents |
|---|---|
| `packages/codeupipe/` | The `codeupipe` package: `core/`, `compile/` (the compiler), `config.py` |
| `packages/codeupipe-lint/` | The `codeupipe-lint` package: `anonymous_steps/`, `invariants/` |
| `packages/codeupipe-ts/` | The TypeScript runtime, with its tests and its example |
| `packages/codeupipe-lint-ts/` | The TypeScript linter, with its tests |
| `packages/codeupipe-compile-ts/` | The TypeScript compiler, with its tests |
| `packages/codeupipe-rs/` | The Rust runtime, with its tests and its examples |
| `packages/codeupipe-lint-rs/` | The Rust linter, with its tests. A Cargo workspace of its own |
| `packages/codeupipe-compile-rs/` | The Rust compiler, with its tests. A Cargo workspace of its own |
| `packages/codeupipe-go/` | The Go runtime, with its tests and its example. A Go module of its own |
| `packages/codeupipe-lint-go/` | The Go linter, with its tests. A Go module of its own |
| `packages/codeupipe-compile-go/` | The Go compiler, with its tests. A Go module of its own |
| `packages/codeupipe-cpp/` | The C++ runtime, with its tests and its example. A CMake project |
| `packages/codeupipe-lint-cpp/` | The C++ linter, with its tests. A CMake project |
| `packages/codeupipe-compile-cpp/` | The C++ compiler, with its tests. A CMake project |
| `packages/codeupipe-syntax-cpp/` | The reader of C++ source and of JSON, for the linter, the compiler, `codeupipe add` and the C++ conformance runner |
| `packages/codeupipe-kt/` | The Kotlin runtime, with its tests and its examples. The Kotlin code is one Gradle build, with `settings.gradle.kts` at the root |
| `packages/codeupipe-lint-kt/` | The Kotlin linter, with its tests |
| `packages/codeupipe-compile-kt/` | The compiler from Kotlin to plain Kotlin, with its tests |
| `packages/codeupipe-syntax-kt/` | The reader of Kotlin source and of JSON, for the linter, the compiler, `codeupipe add` and the Kotlin conformance runner |
| `packages/codeupipe-swift/` | The Swift runtime, with its tests and its examples. The Swift code is one SwiftPM package, with `Package.swift` at the root |
| `packages/codeupipe-lint-swift/` | The Swift linter, with its tests |
| `packages/codeupipe-compile-swift/` | The compiler from Swift to plain Swift, with its tests |
| `packages/codeupipe-syntax-swift/` | The reader of Swift source and of JSON, for the linter, the compiler, `codeupipe add` and the Swift conformance runner |
| `packages/codeupipe-add`, `-add-ts`, `-add-rs`, `-add-go`, `-add-cpp`, `-add-kt`, `-add-swift` | `codeupipe add` in each language, judged by `python conformance/add.py` |
| `conformance/` | The contract ([API.md](conformance/API.md)), the cases, the runners, the benchmark |
| `tests/` | The tests for the two Python packages |
| `examples/pricing/` | The example, with its test in `tests/examples/` |
| `scorecard/` | The comparison of the compiled code with the dynamic run on random pipelines |
| `docs/` | Reference for the compiler and the config file |

The root `pyproject.toml` is not a package. It holds the test settings. The
root `package.json` is not a package: it makes the three TypeScript packages
one npm workspace. The root `Cargo.toml` is not a package either: it makes
the Rust runtime and its conformance runner one Cargo workspace, which
builds with no download. The Rust linter needs `syn`, so it is a workspace
of its own. The Go runtime, linter, compiler and conformance runner are four Go
modules; the `go.mod` of each one but the runtime points at the runtime
with a `replace`.

## Other languages

The contract and the conformance cases do not depend on a language. Python
is the first runtime and TypeScript is the second
([packages/codeupipe-ts/](packages/codeupipe-ts/)), with its own linter and
its own compiler. Rust is the third
([packages/codeupipe-rs/](packages/codeupipe-rs/)), with its own linter and
its own compiler; its plan is [docs/rust-plan.md](docs/rust-plan.md). Go is
the fourth ([packages/codeupipe-go/](packages/codeupipe-go/)), with its own
linter and its own compiler; its plan is
[docs/go-plan.md](docs/go-plan.md). C++ is the fifth
([packages/codeupipe-cpp/](packages/codeupipe-cpp/)), with its own linter
and its own compiler. Kotlin is the sixth
([packages/codeupipe-kt/](packages/codeupipe-kt/)), with its own linter and
its own compiler. Swift is the seventh
([packages/codeupipe-swift/](packages/codeupipe-swift/)), with its own linter and
its own compiler. A runtime in another language must implement the contract and
add a conformance runner:
[conformance/languages/](conformance/languages/README.md).

## License

Apache License 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
