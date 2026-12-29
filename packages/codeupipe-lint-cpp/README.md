<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-lint for C++

A linter for C++ code that uses codeupipe. It reads the source and does not
run or compile it. The linter is a codeupipe pipeline:
[lint_pipeline.hpp](include/cup_lint/lint_pipeline.hpp). It has no
dependencies.

The version is below 1.0: the package is not stable yet. It is a tool for the
developer: a project that uses codeupipe does not need it to build or to run.

```bash
cmake -B build && cmake --build build

codeupipe-lint .                        # files or directories
codeupipe-lint --exclude '*/generated/*' .
codeupipe-lint --disable CUP-I005 .
codeupipe-lint --strict .               # a warning fails the run too
codeupipe-lint --rules                  # list the rule ids
codeupipe-lint                          # paths come from cup.config.json
```

Each finding is one line, and the message names the fix:

```
path:line:col  CUP-A005 unnamed-pipeline-step  Step `codeupipe::Pipeline()` is a plain Pipeline, nested as a step. A nested pipeline must be (...)
```

Exit code: **0** no findings, **1** findings, **2** a path could not be
read or the arguments cannot be used.

## Rules

The ids are those of the other linters.

| id | slug | what |
|---|---|---|
| CUP-I000 | parse-error | a string, a comment or a bracket has no end |
| CUP-A003 | local-type-step | a step of a class that is declared in a function |
| CUP-A005 | unnamed-pipeline-step | a plain `Pipeline` nested as a step |
| CUP-I003 | state-read-in-step | a Filter or a Predicate reads the State of a pipeline: `.state()`, or a member of the type `State` |
| CUP-I004 | write-outside-filter | a Tap, a Predicate or a Hook takes the `const` off its payload with `const_cast` |
| CUP-I005 | one-primitive-per-file | a second primitive at the top level of a file |
| CUP-I006 | primitive-file-name | the file name is not the class name in snake_case |
| CUP-I007 | primitive-role-suffix | the class name does not end with its role |
| CUP-I008 | logic-outside-primitive | **a warning.** A function, a method of a class that is not a primitive, or a variable of the top level has logic (`if`, `switch`, a loop, `goto`) |
| CUP-I009 | marker-allows-nothing | **a warning.** A `cup: allow-...` comment that allowed no finding |

A step is the argument of `add_filter`, `add_tap` or `add_pipeline`, on any
object, and the two arguments of `add_valve(predicate, filter)`. A class is a
primitive when it derives from `codeupipe::Filter`, `FilterOf<..>`, or the
same for `Predicate`, `Tap`, `Hook` and `Pipeline`.

## Rules that the compiler checks

The types of the C++ runtime refuse these, so the linter has no rule for them:

| id | In C++ |
|---|---|
| CUP-A001, A002 | A function or a lambda does not derive from `Filter` or `Tap` |
| CUP-A008 | Nor from `Predicate` |
| CUP-A009 | An object with no class does not exist in C++ |
| CUP-I001 | The data of a Payload is private |

A plain write to the payload of a Tap, a Predicate or a Hook does not compile
either: it is `const`. CUP-I004 is for the cast that takes it off.

## Turn a finding off

- **One line.** A comment on the line of the finding, on the line of the
  `add_...` call around it, or alone on the line directly above:
  `// cup: allow-anonymous` for a CUP-A finding; `// cup: allow-state-read`,
  `allow-shared-file`, `allow-name`, `allow-plain` for a CUP-I finding. Any
  text can follow the marker, so say why. A finding of a function is on the
  line of its name: for a template, the comment is between `template <...>`
  and that line.
- **A rule or a path**, for the project, in `cup.config.json`
  ([docs/config.md](../../docs/config.md)): `lint.disable`, `lint.exclude`,
  `lint.paths`. The file is used only when no paths are given.

## Limits

- The linter knows no types and expands no macros
  ([codeupipe-syntax-cpp](../codeupipe-syntax-cpp/README.md)). A syntax error
  that is not an open string, comment or bracket is for the compiler.
- A name is followed to the value that the same function gave it, before the
  call. A parameter, a member and the result of a call are not followed.
- A method that is defined outside of its class (`void
  DiscountFilter::call(..)` in a `.cpp` file) is that of a primitive when the
  name of the class ends with a role.
- It skips `testdata`, `vendor` and `third_party`, each directory whose name
  starts with `.` or `_`, and each directory that CMake builds in.
- A file whose name ends with `_test` is not checked by CUP-I005 to I008.

## Development

```bash
cmake -B build && cmake --build build && ctest --test-dir build
```

## License

Apache License 2.0.
