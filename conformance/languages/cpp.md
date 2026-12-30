<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# C++

The packages are [codeupipe-cpp](../../packages/codeupipe-cpp/README.md),
[codeupipe-lint-cpp](../../packages/codeupipe-lint-cpp/README.md),
[codeupipe-compile-cpp](../../packages/codeupipe-compile-cpp/README.md) and
[codeupipe-add-cpp](../../packages/codeupipe-add-cpp/README.md). They need
C++20 and CMake.

## The runtime ([API.md](../API.md), "Runtimes")

| | C++ |
|---|---|
| Package | `packages/codeupipe-cpp`: headers, in the namespace `codeupipe` |
| Names | snake_case, as Python |
| Run | `run(p)` is sync, and `run(p, state)` for the caller's State. There is no async run |
| Absent | `get` gives a null `Value`, for an absent key and for a JSON null; `has` tells them apart |
| Label of a step | The name of the step's class, from `typeid`, without its namespace |
| Compile | `packages/codeupipe-compile-cpp`: a struct with one field for each key |
| Linter | `packages/codeupipe-lint-cpp` |
| A type of your own | A type with `copy() const`, then `PipelineOf<Order>`, `FilterOf<Order>` |

- **No async run.** C++20 has coroutines and no standard task type or event
  loop. A step that waits blocks its thread, and many threads can run one
  Pipeline. So the contract is that of Go.
- **Refused when added, at compile time.** A step derives from its role, so a
  lambda is not a step and the arguments of `add_valve` are in one order
  only. A Tap, a Hook and a Predicate get a `const Payload&`, so they cannot
  write. A null `shared_ptr` compiles; it throws when it is added.
- **Values.** A value is a `codeupipe::Value`: null, a bool, a `double`, a
  string, a list or a map. The keys are in the order of their names.
- **`copy` copies the values too.** A C++ value owns what it holds, so a copy
  shares nothing.
- **A failure is an exception**, of any type. State and Hooks have it as a
  `std::exception_ptr`.
- **A Predicate answers at once.** `test` gives a `bool`, so an async one does
  not compile.
- **A Hook that throws** in `before(step)` or `after(step)` fails that step,
  as in Python and TypeScript: `on_error` is told, and `run` throws the
  exception.

## The targets

| Target | How it runs (offline) |
|---|---|
| `cpp:run` | The Pipeline of the runtime. CMake builds the runner, which has no dependency |
| `cpp:static` | `codeupipe-compile` for C++: each case is written as C++ with a class for each step, compiled, and run as plain code. It shows State and Hooks through `run_observed` |

With no arguments, `run.py` leaves them out when the machine has no `cmake`.

They pass each case that Go passes. The others are about async steps, about a
sync `run` that refuses async work, and, for compiled code, about a Pipeline
object that gives its last State.

## `codeupipe add` ([ADD.md](../ADD.md))

`cpp:add` passes the 47 cases of [add/cases.json](../add/cases.json).

| | C++ |
|---|---|
| Component | `<dir>/discount_filter.hpp`. The default `dir` is `.` |
| Test | `tests/discount_filter_test.cpp`: a program that fails, with no test framework |
| Import | The path from the test: `#include "../src/pricing/discount_filter.hpp"` |
| Filter | `struct DiscountFilter : codeupipe::Filter` with `void call(codeupipe::Payload& payload) const override` |
| Pipeline | `class PricingPipeline : public codeupipe::Pipeline`, which adds its steps in its constructor |
| Step in a layout | `add_filter(DiscountFilter());`, with `#include "discount_filter.hpp"` |
| Nested pipeline in a layout | `add_pipeline(CleanPipeline());` |
| Layout reader | `yaml-cpp`, which CMake finds on the machine or downloads |
