<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# The syntax reader for Kotlin

The linter, the compiler and `codeupipe add` for Kotlin read source with this
package, and the conformance runner reads and writes JSON. It is not for use
outside of this repository, and it can change at any time. It has no dependency.

| File | What it does |
|---|---|
| `Tokenizer.kt` | Cuts a file into tokens, keeps its comments, and pairs its brackets |
| `Scanner.kt` | Finds the imports, classes, functions and variables of a file, and the members of each class |
| `Role.kt` | Says which primitive of codeupipe a class is |
| `JsonReader.kt`, `JsonWriter.kt` | JSON, for the config file and the conformance cases |

## Limits

It reads the shape of the code, not its meaning. The parser of Kotlin is a
part of its compiler, which is a large dependency (about 60 MB) with an API
that changes.

- It knows no types.
- It finds a string, a comment or a bracket that has no end. It does not find
  other syntax errors: the Kotlin compiler does that.

## License

Apache License 2.0.
