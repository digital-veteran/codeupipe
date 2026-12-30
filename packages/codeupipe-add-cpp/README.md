<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-add for C++

`codeupipe add` for C++: it makes the files of a component, ready for the
linter and a first failing test. It follows
[conformance/ADD.md](../../conformance/ADD.md), and the same cases judge it as
the others: `python conformance/add.py cpp:add`.

```bash
cmake -B build && cmake --build build
./build/cup-add filter Discount src/pricing --description "Takes a rate off the price."
# src/pricing/discount_filter.hpp
# tests/discount_filter_test.cpp
./build/cup-add --layout cup.layout.yaml
```

It runs in the root of the project. Exit code: **0** the files are made, **1**
a file exists, **2** the arguments cannot be used. With 1 or 2 nothing is
written. With `--layout`, a file that exists is kept, and two components that
would have the same file are refused.

- **The component** is a header with one class that does nothing. With no
  directory it is in the root of the project.
- **The test** is `tests/<name>_test.cpp`, a program with a `main` that fails
  with `Write the acceptance case for DiscountFilter.` It needs no test
  framework: C++ has none of its own, and a project puts the case in the form
  that it uses. The include paths must have that of codeupipe:
  `target_link_libraries(... codeupipe::codeupipe)`.
- The command does not edit a `CMakeLists.txt`. Add the test to it.

The YAML reader, for `--layout`, is
[yaml-cpp](https://github.com/jbeder/yaml-cpp). CMake uses that of the
machine when it finds one, and else downloads version 0.9.0 when it configures.

## Development

The command is two pipelines: [add_pipeline.hpp](include/cup_add/add_pipeline.hpp)
and [layout_pipeline.hpp](include/cup_add/layout_pipeline.hpp).

```bash
cmake -B build && cmake --build build && ctest --test-dir build
```

## License

Apache License 2.0.
