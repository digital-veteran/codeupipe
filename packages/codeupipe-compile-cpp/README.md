<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-compile for C++

Writes a codeupipe pipeline in C++ as plain C++: a struct with one field for
each key that the steps use, and the classes of the steps on that struct,
with no codeupipe. It reads the source and does not run it.

**The rule: code that compiles gives the same output as the pipeline. A
pipeline for which the compiler cannot keep that rule is refused, with the
place named.** A pipeline that compiles and then behaves in a different way
is a bug.

The compiler is a codeupipe pipeline
([compile_pipeline.hpp](include/cup_compile/compile_pipeline.hpp)) and has no
dependencies. The version is below 1.0: the package is not stable yet.

```bash
cmake -B build && cmake --build build
./build/codeupipe-compile tests/fixtures/pricing PricingPipeline
```

Add `--out <folder>/<file>.hpp` to write a file. The paths are the files (or
directories) of the pipeline and its steps; the last argument is the name of
the pipeline class. With no `--out`, the code goes to stdout. `--namespace`
names the namespace of the output; the default is the name of the output
file. Exit code: **0** the code is written, **1** the pipeline is refused,
**2** the command could not run. Nothing is written on 1 or 2.

## What you get

One header, which needs C++20 and only the standard library:

```cpp
struct PricingData {
    std::optional<double> price;  // The key "price".
    std::optional<double> qty;  // The key "qty".
    std::optional<bool> bulk;  // The key "bulk".
};

pricing::PricingData data;
data.price = 100;
data.qty = 12;
pricing::PricingData out = pricing::run(data);
```

`run` takes the struct and returns a new one; the caller's is not changed.
`run_observed(data, state, {&observer})` is the same run, with the executed
and skipped steps and the Tap errors in `state`, the time of each step when
`state.timing` is set, and each `Observer` told what a Hook is told. See
[tests/expected/](tests/expected/).

## What compiles

| Shape | Plain form |
|---|---|
| The constructor of a pipeline class | `run`. It only adds steps (a `const auto name = value;` is allowed) |
| Filter, Predicate, Tap | The same class, on the struct, with its members, its constructor and its code |
| `add_pipeline(CleanPipeline())` | A function that runs the steps of `CleanPipeline` |
| A step made as `T(literal)`, `T{literal}` or `std::make_shared<T>(literal)` | One instance, made on its first use |
| `payload.get(K)`, `get(K, fallback)`, with or without `number_or(..)`, `as_string()` and the others | The field |
| `payload.has(K)`, `insert`, `remove` | The field |
| `use_hook(H())` on the outer pipeline | A class that derives from `Observer`. `run` and `run_observed` both tell it |
| Constants, functions and types of the files that a step uses | Copied into the module |
| The `#include` lines of the files that have a step | The same |

**The type of a key.** A key is a `double`, a `bool` or a `std::string` when
each write and each read shows that one type. Each other key is a `Value`: a
list, a map, null, two types, a type that the compiler does not know, or a
key that is only tested or passed on. The module then has the `Value` of the
runtime in it, with the same methods. Each field is a `std::optional`,
because a Payload can lack a key.

## What is refused

| Shape | What to do |
|---|---|
| `observe` with lineage | Turn lineage off, or run the pipeline itself |
| A Hook on a nested pipeline | Add it to the outer pipeline |
| A plain `Pipeline`, or a pipeline with settings or members | Write a class that adds its steps |
| A setting that is not a literal or a constant | Write it as one |
| A step with a `mutable` member, a `static` variable or a pointer to a value, or that uses code with one | Keep what a run changes in the Payload |
| `shop::rate` where `rate` is also a local, a parameter or a member, or a function of two namespaces | Give one of them another name |
| A key in a name that a local hides | Write the key, or give the local another name |
| A step with another base class, a template, or a method whose body is not in the class | Write the step as one class |
| A variable of the program | Use a constant |
| A key that is not a literal, a constant or a setting | Write the key, or give it as a setting |
| `payload.copy()` that no name keeps | Write `auto draft = payload.copy();` |
| A merge of a Payload from elsewhere | Merge a copy, or `{{"key", value}}` |
| Another method of the Payload (`trace_id`, `lineage`...), or the Payload given to other code | Use only get, has, insert, remove, merge, copy and to_dict. A method of the step itself can take the Payload |
| A chain of writes | Write one key in each statement |
| `insert(K, {1, 2})` | Name the type: `codeupipe::Value::List{1, 2}` |
| A step for a type of your own (`FilterOf<Order>`) | It has a struct already |
| A step with no source in the paths | Give the file of each step |

The tests for the refusals are in
[compile_test.cpp](tests/compile_test.cpp).

## The Payload as a whole

`to_dict`, `copy` and `merge` compile.

- When a step calls `to_dict`, the struct has one more field, `cup_other`,
  for the keys that no step names. Give them there to have them in the map.
- A field has one type. A key that the steps only write takes the type that
  they write, so the caller cannot give it a value of another type.

## What the compiled code does not have

- **Lineage**, and a **Payload**: the caller gives and gets the struct.
- **A State object on the pipeline.** You give the `State` to `run_observed`.

## Limits

The compiler reads C++ with
[codeupipe-syntax-cpp](../codeupipe-syntax-cpp/README.md), not with a C++
compiler: it expands no macros, and a type that its text does not show is a
`Value`. A step whose code has an `#if` with an `#else`, or a macro of its own
file, gives a module that does not build. An error in the C++ of a step is
found when the module is built.

## How fast

The pricing fixture without its Tap, which prints (`g++ -O2`, on a small
Linux container):

| | time |
|---|---|
| `Pipeline::run` | about 280 ns |
| Compiled `run` | about 3 ns |

The more a step does, the less the pipeline costs next to it: with steps of
real work the gain is small.

## How it is checked

- [same_output_test.cpp](tests/same_output_test.cpp): the modules of
  `tests/expected/` give the output, errors, State and Hook events of the
  pipelines that they come from.
- [compile_test.cpp](tests/compile_test.cpp): the compiler writes those
  modules (`UPDATE_EXPECTED=1` writes them again), and refuses the shapes
  above.
- `python conformance/run.py cpp:static` compiles each shared case and judges
  the plain code.

## License

Apache License 2.0.
