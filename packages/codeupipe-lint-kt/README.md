<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-lint for Kotlin

A linter for Kotlin code that uses codeupipe. It reads the source and does not
run or compile it. The linter is a codeupipe pipeline:
[LintPipeline.kt](src/main/kotlin/codeupipe/lint/LintPipeline.kt). It has no
dependencies.

The version is below 1.0: the package is not stable yet. It is a tool for the
developer: a project that uses codeupipe does not need it to build or to run.

```bash
gradle :codeupipe-lint-kt:installDist   # in the root of the repository
# packages/codeupipe-lint-kt/build/install/codeupipe-lint/bin/codeupipe-lint

codeupipe-lint .                        # files or directories
codeupipe-lint --exclude '*/generated/*' .
codeupipe-lint --disable CUP-I005 .
codeupipe-lint --strict .               # a warning fails the run too
codeupipe-lint --rules                  # list the rule ids
codeupipe-lint                          # paths come from cup.config.json
```

Each finding is one line, and the message names the fix. Exit code: **0** no
findings, **1** findings, **2** a path could not be read or the arguments
cannot be used.

## Rules

The ids are those of the other linters.

| id | slug | what |
|---|---|---|
| CUP-I000 | parse-error | a string, a comment or a bracket has no end |
| CUP-A003 | local-type-step | a step of a class that is declared in a function |
| CUP-A005 | unnamed-pipeline-step | a plain `Pipeline` nested as a step |
| CUP-A009 | anonymous-object-step | a step that is an object expression, `object : Filter { .. }` |
| CUP-I003 | state-read-in-step | a Filter or a Predicate reads the State of a pipeline |
| CUP-I004 | write-outside-filter | a Tap, a Predicate or a Hook writes to its payload: `insert`, `remove`, `merge` or `withTrace` |
| CUP-I005 | one-primitive-per-file | a second primitive at the top level of a file |
| CUP-I006 | primitive-file-name | the file name is not the class name |
| CUP-I007 | primitive-role-suffix | the class name does not end with its role |
| CUP-I008 | logic-outside-primitive | **a warning.** A function, a property, or a method of a class that is not a primitive has logic (`if`, `when`, a loop, `?:`) |
| CUP-I009 | marker-allows-nothing | **a warning.** A `cup: allow-...` comment that allowed no finding |

A step is the argument of `addFilter`, `addTap` or `addPipeline`, on any
object, and the two arguments of `addValve(predicate, filter)`. A class is a
primitive when it has a supertype `Filter`, `AsyncFilter`, `FilterOf<..>`, or
the same for `Predicate`, `Tap`, `Hook` and `Pipeline`, and the file does not
import that name from another library.

## Rules that the compiler checks

The types of the Kotlin runtime refuse these, so the linter has no rule for
them:

| id | In Kotlin |
|---|---|
| CUP-A001, A002 | A function or a lambda is not a `Filter` or a `Tap` |
| CUP-A008 | Nor a `Predicate` |
| CUP-I001 | The data of a Payload is private |

## Turn a finding off

- **One line.** A comment on the line of the finding, on the line of the
  `add..` call around it, or alone on the line directly above:
  `// cup: allow-anonymous` for a CUP-A finding; `// cup: allow-state-read`,
  `allow-outside-write`, `allow-shared-file`, `allow-name`, `allow-plain` for
  a CUP-I finding. Any text can follow the marker, so say why.
- **A rule or a path**, for the project, in `cup.config.json`
  ([docs/config.md](../../docs/config.md)): `lint.disable`, `lint.exclude`,
  `lint.paths`. The file is used only when no paths are given.

## Limits

- The linter knows no types ([codeupipe-syntax-kt](../codeupipe-syntax-kt/README.md)).
  A syntax error that is not an open string, comment or bracket is for the
  compiler.
- A name is followed to the value that the same function gave it, before the
  call. A parameter, a member and the result of a call are not followed.
- A write through another name of the payload (`val p = payload`) is not found.
- It skips `testdata`, `vendor`, `third_party` and `node_modules`, each
  directory whose name starts with `.` or `_`, and the `build` directory of
  Gradle.
- A file in `src/test`, or whose name ends with `Test`, is not checked by
  CUP-I005 to I008.

## Development

```bash
gradle :codeupipe-lint-kt:test
```

## License

Apache License 2.0.
