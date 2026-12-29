<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-add for Swift

`codeupipe add` for Swift: it makes the files of a component, ready for the
linter and a first failing test. It follows
[conformance/ADD.md](../../conformance/ADD.md), and the same cases judge it as
the others: `python conformance/add.py swift:add`.

```bash
cd packages/codeupipe-add-swift
swift build --product cup-add    # .build/debug/cup-add

cup-add filter Discount Sources/Pricing --description "Takes a rate off the price."
# Sources/Pricing/DiscountFilter.swift
# Tests/PricingTests/DiscountFilterTests.swift
cup-add --layout cup.layout.yaml
```

It runs in the root of the project, next to `Package.swift`. Exit code: **0**
the files are made, **1** a file exists, **2** the arguments cannot be used.
With 1 or 2 nothing is written. With `--layout`, a file that exists is kept.

- **The component** is a file with one type that does nothing. With no
  directory it is in the first target of `Package.swift` that is not a test
  target.
- **The test** is in the test target of that module: `Tests/PricingTests` for
  the target `Pricing`. It uses XCTest, and fails with `Write the acceptance
  case for DiscountFilter.`
- The command makes the sync forms. For a step that waits, change `Filter` to
  `AsyncFilter`, and add `async` to its method.
- The command reads `Package.swift` and does not edit it. A new directory needs
  a `.target` and a `.testTarget` there.

The YAML reader, for `--layout`, is [Yams](https://github.com/jpsim/Yams). It
is why this is a package of its own: the others have no dependencies.

## Development

The command is two pipelines:
[AddPipeline.swift](Sources/CupAdd/AddPipeline.swift) and
[LayoutPipeline.swift](Sources/CupAdd/LayoutPipeline.swift).

```bash
swift test    # in this directory
```

## License

Apache License 2.0.
