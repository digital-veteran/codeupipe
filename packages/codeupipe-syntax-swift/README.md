<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# The syntax reader for Swift

The linter, the compiler and `codeupipe add` for Swift read source with this package, and the
conformance runner reads its cases with it. It is not for use outside of this repository, and it can change at
any time. It depends on the Swift runtime only.

| File | What it does |
|---|---|
| `Tokenizer.swift` | Cuts a file into tokens, keeps its comments, and pairs its brackets |
| `Scanner.swift` | Finds the imports, types, functions and variables of a file, and the members of each type |
| `Role.swift` | Says which primitive of codeupipe a type is |
| `JsonReader.swift` | JSON, for the config file and the conformance cases |

## Limits

It reads the shape of the code, not its meaning. The parser of Swift,
swift-syntax, is a large dependency with a version for each Swift version.

- It knows no types.
- It finds a string, a comment or a bracket that has no end. It does not find
  other syntax errors: the Swift compiler does that.
- Of an `#if` with an `#else`, it reads the first part.

## License

Apache License 2.0.
