<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-add for Kotlin

`codeupipe add` for Kotlin: it makes the files of a component, ready for the
linter and a first failing test. It follows
[conformance/ADD.md](../../conformance/ADD.md), and the same cases judge it as
the others: `python conformance/add.py kotlin:add`.

```bash
gradle :codeupipe-add-kt:installDist    # in the root of the repository
# packages/codeupipe-add-kt/build/install/cup-add/bin/cup-add

cup-add filter Discount src/main/kotlin/pricing --description "Takes a rate off the price."
# src/main/kotlin/pricing/DiscountFilter.kt
# src/test/kotlin/pricing/DiscountFilterTest.kt
cup-add --layout cup.layout.yaml
```

It runs in the root of the project. Exit code: **0** the files are made, **1**
a file exists, **2** the arguments cannot be used. With 1 or 2 nothing is
written. With `--layout`, a file that exists is kept, and two components whose
files have names that differ only in the case of their letters are refused.

- **The component** is a file with one class that does nothing. With no
  directory it is in `src/main/kotlin`. The package is the path after
  `src/main/kotlin/` (or another `src/<set>/kotlin/`), or after `src/`.
- **The test** is in `src/test/kotlin` of the same module. It uses
  `kotlin.test`, and fails with `Write the acceptance case for
  DiscountFilter.`
- The command makes the sync forms. For a step that waits, change `Filter` to
  `AsyncFilter`, and `fun` to `suspend fun`.
- The command does not edit a `build.gradle.kts`. It needs
  `testImplementation(kotlin("test"))`.

The YAML reader, for `--layout`, is
[SnakeYAML](https://bitbucket.org/snakeyaml/snakeyaml).

## Development

The command is two pipelines:
[AddPipeline.kt](src/main/kotlin/codeupipe/add/AddPipeline.kt) and
[LayoutPipeline.kt](src/main/kotlin/codeupipe/add/LayoutPipeline.kt).

```bash
gradle :codeupipe-add-kt:test
```

## License

Apache License 2.0.
