<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# The syntax reader for C++

The linter, the compiler and `codeupipe add` for C++ read source with this
package, and the conformance runner reads JSON. It is not for use outside of
this repository, and it can change at any time. It is headers only, and it has no dependency but the runtime.

| Header | What it does |
|---|---|
| `tokenizer.hpp` | Cuts a file into tokens, keeps its comments and includes, and pairs its brackets |
| `scanner.hpp` | Finds the classes, functions and variables of a file, and the members of each class |
| `json.hpp` | Reads JSON, for the config file and the conformance cases |

## Limits

It reads the shape of the code, not its meaning. C++ has no parser in its
standard library, and a complete one (libclang) is a large dependency.

- It knows no types and expands no macros.
- It finds a string, a comment or a bracket that has no end. It does not find
  other syntax errors: the C++ compiler does that.
- Of an `#if` with an `#else`, it reads the first branch only.
  A bracket that opens in one `#if` and closes in another can then look as if it
  has no end.

## License

Apache License 2.0.
