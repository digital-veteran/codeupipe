<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-compile for Swift

Writes a codeupipe pipeline in Swift as plain Swift: a struct with one
property for each key that the steps use, and the types of the steps on that
data, with no codeupipe. It reads the source and does not run it.

**The rule: code that compiles gives the same output as the pipeline. A
pipeline for which the compiler cannot keep that rule is refused, with the
place named.** A pipeline that compiles and then behaves in a different way
is a bug.

The compiler is a codeupipe pipeline
([CompilePipeline.swift](Sources/CodeupipeCompile/CompilePipeline.swift)) and
has no dependencies. The version is below 1.0: the package is not stable yet.

```bash
swift build --product codeupipe-compile    # in the root of the repository
.build/debug/codeupipe-compile packages/codeupipe-swift/Examples/Pricing PricingPipeline
```

Add `--out <File>.swift` to write a file. The paths are the files (or
directories, with those in them) of the pipeline and its steps; the last
argument is the name of the pipeline class. With no `--out`, the code goes to
stdout. `--name` is the name of the enum in the output; the default is
`Pricing` for `PricingPipeline`. Exit code: **0** the code is written, **1**
the pipeline is refused, **2** the command could not run. Nothing is written
on 1 or 2.

## What you get

One file, which needs only the standard library, and what the steps import:

```swift
public struct PricingData: Equatable, Sendable {
    /// The key "price".
    public var price: Double?
    /// The key "qty".
    public var qty: Double?
    /// The key "bulk".
    public var bulk: Bool?
}

let out = try Pricing.run(PricingData(price: 100, qty: 12))
```

`Pricing` is an enum that holds the rest, so two modules can be in one target.
`Pricing.runObserved(data, state: &state, observers: [observer])` is the same
run, with the executed and skipped steps and the Tap errors in `state`, the
time of each step with `Pricing.State(timing: true)`, and each
`Pricing.Observer` told what a Hook is told. See
[Tests/Expected/](Tests/Expected/).

**A pipeline that waits.** With an `AsyncFilter`, an `AsyncTap` or an
`AsyncHook` in the pipeline, the module has `runAsync` in the place of `run`.
It, `runObserved` and the methods of `Observer` are `async`.

## What compiles

| Shape | Plain form |
|---|---|
| The `init` of a pipeline class | `run`. It only adds steps (a `let name = value` is allowed) |
| Filter, Predicate, Tap, and the async ones | The same struct or final class, on the data, with its members and its code |
| `addPipeline(CleanPipeline())` | A function that runs the steps of `CleanPipeline` |
| A step made as `T(literal)` or `T(name: literal)` | One instance |
| `payload.get(K)?.number`, `.bool`, `.string`; `payload.get(K)`, `get(K, fallback)` | The property |
| `payload.has(K)`, `insert`, `remove` | The property |
| `useHook(H())` on the outer pipeline | A type that is an `Observer`. `run` and `runObserved` both tell it |
| Constants, functions, types and extensions of the files that a step uses | Copied into the module, private to the file. A private name means what it means in its own file |
| The imports of the files that have a step | The same |

**The type of a key.** A key is a `Double`, a `Bool` or a `String` when each
write and each read shows that one type. Each other key is a `Pricing.Value`,
which is the `Value` of codeupipe: a list, a map, null, two types, a type that
the compiler does not know, or a key that is only tested or passed on. A
property is nil when the key is absent, and `.null` when its value is null.

## What is refused

| Shape | What to do |
|---|---|
| `observe` with lineage | Turn lineage off, or run the pipeline itself |
| A Hook on a nested pipeline | Add it to the outer pipeline |
| A plain `Pipeline`, or a pipeline with settings, members or an extension | Write a class that adds its steps |
| A setting that is not a literal or a constant | Write it as one |
| A step that keeps something between runs: a class with a `var`, a static `var`, a lock | Keep what a run changes in the Payload |
| A step with another supertype, type parameters, an extension or two inits | Write the step as one type |
| A variable of the program, also a static one, or a value that has an object of a class in it | Use a constant |
| A name that is not the same in two files | Give one another name |
| An operator that is declared outside of a type of the files | Write a function |
| An `#else`, or a declaration inside of an `#if` | Write it with no `#if` |
| A key that is not a literal, a constant or a setting | Write the key, or give it as a setting |
| `payload.copy()` that no name keeps | Write `var draft = payload` |
| A merge of a Payload from elsewhere | Merge a copy, or `["key": value]` |
| Another member of the Payload (`traceId`, `lineage`...), or the Payload given to other code | Use only get, has, insert, remove, merge, copy and toDict. A method of the step itself can take the Payload |
| A write in an expression | Write one key in each statement |
| An extension of the Payload | Give the Payload as a parameter |
| A step for a type of your own (`FilterOf`) | It has a type already |
| A step with no source in the paths | Give the file of each step |

The tests for the refusals are in
[CompileTests.swift](Tests/CodeupipeCompileTests/CompileTests.swift).

## The Payload as a whole

`toDict`, `copy` and `merge` compile.

- When a step calls `toDict`, the data has one more property, `cupOther`, for
  the keys that no step names. Give them there to have them in the map.
- A property has one type. A key that the steps only write takes the type that
  they write, so the caller cannot give it a value of another type.

## What the compiled code does not have

- **Lineage**, and a **Payload**: the caller gives and gets the struct.
- **A State object on the pipeline.** You give the `State` to `runObserved`.

## Limits

The compiler reads Swift with
[codeupipe-syntax-swift](../codeupipe-syntax-swift/README.md), not with the
Swift compiler: a type that its text does not show is a `Value`. An error in
the Swift of a step is found when the module is built.

In a directory, it reads what the linter reads: not `.build`, `vendor` and
their like, and it does not follow a link to a directory.

The import of a module whose source is given is left out: the compiler knows it
by a directory with the name of the module, as in `Sources/Shop`.

## How fast

The pricing example without its Tap, which prints (Swift 6.2, a release build,
on a small Linux container):

| | time |
|---|---|
| `Pipeline.run`, with the Payload made | about 1400 ns |
| Compiled `run`, with the data made | about 3 ns |

The more a step does, the less the pipeline costs next to it: with steps of
real work the gain is small.

## How it is checked

- [SameOutputTests.swift](Tests/CodeupipeCompileTests/SameOutputTests.swift):
  the modules of `Tests/Expected/` give the output, errors, State and Hook
  events of the pipelines that they come from.
- [CompileTests.swift](Tests/CodeupipeCompileTests/CompileTests.swift): the
  compiler writes those modules (`UPDATE_EXPECTED=1` writes them again), and
  refuses the shapes above.
- `python conformance/run.py swift:static` compiles each shared case and judges
  the plain code.

## License

Apache License 2.0.
