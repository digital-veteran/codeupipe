<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe for C++

codeupipe is a library for writing a program as a pipeline of small steps.
This is the C++ runtime. It is headers only, and it has no dependencies.

It implements the same contract as the other packages:
[conformance/API.md](../../conformance/API.md), and passes its conformance
cases (`python conformance/run.py cpp:run`), without those for async steps.
Its linter is [codeupipe-lint for C++](../codeupipe-lint-cpp/README.md).
[codeupipe-compile for C++](../codeupipe-compile-cpp/README.md) writes a
pipeline as plain C++.

The version is below 1.0: the package is not stable yet, and a new version
can change in a way that is not compatible.

It needs C++20: GCC 12, Clang 16 (with libc++ or libstdc++), Visual Studio
2022, or later. With CMake 3.20 or later:

```cmake
include(FetchContent)
FetchContent_Declare(codeupipe
    GIT_REPOSITORY https://github.com/orchestrate-solutions/codeupipe
    GIT_TAG main
    SOURCE_SUBDIR packages/codeupipe-cpp)
FetchContent_MakeAvailable(codeupipe)
target_link_libraries(shop PRIVATE codeupipe::codeupipe)
```

Without CMake, add `packages/codeupipe-cpp/include` to the include paths.

## The eight primitives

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

## Example

[examples/pricing/](examples/pricing/) has one class in each file. The
pipeline file adds them.

```cpp
// discount_filter.hpp
class DiscountFilter : public codeupipe::Filter {
 public:
    explicit DiscountFilter(double rate) : rate_(rate) {}

    void call(codeupipe::Payload& payload) const override {
        const double price = payload.get("price").number_or(0);
        payload.insert("price", std::round(price * (1 - rate_) * 100) / 100);
    }

 private:
    double rate_;
};
```

```cpp
// at_least_predicate.hpp
class AtLeastPredicate : public codeupipe::Predicate {
 public:
    AtLeastPredicate(std::string key, double minimum) : key_(std::move(key)), minimum_(minimum) {}

    bool test(const codeupipe::Payload& payload) const override {
        return payload.get(key_).number_or(0) >= minimum_;
    }

 private:
    std::string key_;
    double minimum_;
};
```

```cpp
// pricing_pipeline.hpp
class PricingPipeline : public codeupipe::Pipeline {
 public:
    PricingPipeline() {
        add_filter(DiscountFilter(0.1));
        // MarkBulkFilter runs only when the predicate is true.
        add_valve(AtLeastPredicate("qty", 10), MarkBulkFilter());
        // A Tap only reads. If it fails, State records the error and the run goes on.
        add_tap(AuditTap());
    }
};
```

```cpp
PricingPipeline pipeline;
codeupipe::Payload result = pipeline.run({{"price", 100}, {"qty", 12}});
std::cout << result.to_dict();
// {"bulk": true, "price": 90, "qty": 12}
```

```bash
cmake -B build && cmake --build build && ./build/pricing
```

## A payload of your own

`Payload` is the default, and it stays the default: a map of JSON-shaped
values that any developer can read, in any runtime of codeupipe.

You can opt in to a type of your own, such as the struct that you would
write anyway. Give it a `copy() const` method, and the steps of that pipeline
take the struct:

```cpp
struct Order {
    double price = 0;
    double qty = 0;
    bool bulk = false;

    Order copy() const { return *this; }
};

struct MarkBulkFilter : codeupipe::FilterOf<Order> {
    void call(Order& order) const override { order.bulk = true; }
};

codeupipe::PipelineOf<Order> pipeline;
pipeline.add_valve(BulkPredicate(), MarkBulkFilter());
```

Each primitive has a generic form, `FilterOf<P>`, `PredicateOf<P>`,
`TapOf<P>`, `HookOf<P>` and `PipelineOf<P>`, and a short name for the
Payload: `Filter` is `FilterOf<Payload>`, the same type. The rules stay the
same. A step for another type does not compile. Lineage is kept only if the
type also has `stamp(std::string_view label)`.

## Names

The names are those of the contract, in the same case.

| Contract | C++ |
|---|---|
| `add_filter`, `add_valve`, `add_tap`, `add_pipeline`, `use_hook` | The same. Each takes a step by value, or a `std::shared_ptr<const Filter>` for a step whose type is known only at run time |
| `run(p)`, `run(p, state)`, `state`, `labels` | `run(p)`, `run(p, state)`, `state()`, `labels()` |
| `observe(timing, lineage)` | `observe(bool timing, bool lineage = false)` |
| `get`, `has`, `insert`, `remove`, `merge`, `copy`, `to_dict`, `with_trace` | The same |
| `trace_id`, `lineage` | `trace_id()`, `lineage()` |
| Hook: `before`, `after`, `on_error` | The same |
| A named pipeline: `class PricingPipeline(Pipeline)` | A class that derives from `codeupipe::Pipeline` and adds its steps in its constructor |

## Differences from the other languages

- **A value is a `codeupipe::Value`**: null, a bool, a `double`, a string, a
  `Value::List` or a `Value::Map`. There is one number type, as JSON has. A
  value converts to it, so `payload.insert("qty", 12)` is right. Read it with
  `is_number()`, `as_number()`, which throws for another type, or
  `number_or(0)`, which does not. There is one of each for each type.
- **`get(key)` gives a null `Value` when a key is absent.** `has` tells the
  two apart, and `get(key, fallback)` gives the fallback for an absent key.
- **The keys are in the order of their names**, as a `std::map` has them.
- **`get` gives a reference** into the Payload. It is valid until that key is
  written or removed: `const Value& old = payload.get("a");
  payload.insert("a", 1);` changes `old`. Keep a `Value`, not a reference, to
  use it after a write.
- **A Filter changes the Payload in place**, and gives nothing back.
- **A Tap, a Predicate and a Hook get a `const Payload&`**, so a write in
  one does not compile. A step is `const` too: `call`, `test` and `observe`
  are `const` methods, because many threads can run one Pipeline.
- **What the contract refuses when a step is added is a compile error.** A
  lambda is not a Filter, and `add_valve(filter, predicate)` does not
  compile. A null `shared_ptr` compiles; it throws `std::invalid_argument`
  when it is added.
- **`run` is sync, and there is no `run_async`.** C++ has coroutines, and no
  standard type for a task that waits: each program has that of its own
  library. A step that waits blocks its thread, as in Go. **A Pipeline can be
  run from many threads at the same time**, and each run writes into a State
  of its own. Add the steps before the first run.
- **`state()` is the State of the run that started last, once it has
  ended**, and it is a copy. A caller with runs in many threads gives each
  its own: `run(input, state)`.
- **A failure is an exception**, of any type. `run` throws that same
  exception. State and Hooks have it as a `std::exception_ptr`;
  `codeupipe::error_message(error)` gives its text. A crash (`abort`, a null
  pointer) is not an exception: it is not caught.
- **`copy()` copies the values too.** The contract asks for a shallow copy,
  where a list inside is shared. A C++ value owns what it holds, so there is
  nothing to share, and a copy costs more for a large Payload.
- **The label** is the name of the step's class, without its namespace or its
  template arguments. A class with no name gives `anonymous`. It needs RTTI,
  which is on unless a project turns it off.
- **The trace id** is `""` until it is set.
- A Pipeline can be moved and not copied.

## Development

In this directory:

```bash
cmake -B build && cmake --build build --parallel && ctest --test-dir build
cmake -B build-asan -DCUP_SANITIZE=ON      # address and undefined behavior
cmake -B build-tsan -DCUP_SANITIZE_THREAD=ON
```

The format is that of `.clang-format` at the root of the repository. One
primitive is in each file, and the file name is the class name in snake_case.

## License

Apache License 2.0.
