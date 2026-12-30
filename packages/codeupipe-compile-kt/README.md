<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-compile for Kotlin

Writes a codeupipe pipeline in Kotlin as plain Kotlin: a data class with one
property for each key that the steps use, and the classes of the steps on that
data, with no codeupipe. It reads the source and does not run it.

**The rule: code that compiles gives the same output as the pipeline. A
pipeline for which the compiler cannot keep that rule is refused, with the
place named.** A pipeline that compiles and then behaves in a different way
is a bug.

The compiler is a codeupipe pipeline
([CompilePipeline.kt](src/main/kotlin/codeupipe/compile/CompilePipeline.kt))
and has no dependencies. The version is below 1.0: the package is not stable
yet.

```bash
gradle :codeupipe-compile-kt:installDist    # in the root of the repository
cd packages/codeupipe-compile-kt
build/install/codeupipe-compile/bin/codeupipe-compile src/test/fixtures/pricing PricingPipeline
```

Add `--out <folder>/<File>.kt` to write a file. The paths are the files (or
directories, with those in them) of the pipeline and its steps; the last
argument is the name of the pipeline class. With no `--out`, the code goes to
stdout. `--package` names the package of the output; the default is the name
of the output file, in small letters. Exit code: **0** the code is written,
**1** the pipeline is refused, **2** the command could not run. Nothing is
written on 1 or 2.

## What you get

One file, which needs only the standard library:

```kotlin
data class PricingData(
    /** The key "price". */
    var price: Double? = null,
    /** The key "qty". */
    var qty: Double? = null,
    /** The key "bulk". */
    var bulk: Boolean? = null,
)

val out = pricing.run(pricing.PricingData(price = 100.0, qty = 12.0))
```

`run` takes the data and returns a new one; the caller's is not changed.
`runObserved(data, state, listOf(observer))` is the same run, with the executed
and skipped steps and the Tap errors in `state`, the time of each step with
`State(timing = true)`, and each `Observer` told what a Hook is told. See
[src/test/expected/](src/test/expected/).

**A pipeline that waits.** With an `AsyncFilter`, an `AsyncTap` or an
`AsyncHook` in the pipeline, the module has `runAsync` in the place of `run`.
It and `runObserved` are `suspend` functions, and so are the methods of
`Observer`. They need no library.

## What compiles

| Shape | Plain form |
|---|---|
| The `init` block of a pipeline class | `run`. It only adds steps (a `val name = value` is allowed) |
| Filter, Predicate, Tap, and the async ones | The same class or object, on the data, with its members and its code |
| `addPipeline(CleanPipeline())` | A function that runs the steps of `CleanPipeline` |
| A step made as `T(literal)`, `T(name = literal)`, or an `object` | One instance |
| `payload.get(K)`, `get(K, default)`, with or without `as Double`, `as? String` and the others | The property |
| `payload.has(K)`, `insert`, `remove` | The property |
| `useHook(H())` on the outer pipeline | A class that is an `Observer`. `run` and `runObserved` both tell it |
| Constants, functions and types of the files that a step uses | Copied into the module, private. A name means what it means in its own file: the compiler follows the imports and the packages |
| The imports of the files that have a step | The same |

**The type of a key.** A key is a `Double`, a `Boolean` or a `String` when
each write and each read shows that one type. Such a property is null when the
key is absent. Each other key is an `Any?`: a list, a map, null, two types, a
type that the compiler does not know, or a key that is only tested or passed
on. Such a property is `Absent` when the key is absent, because null can be
its value. A run makes each number in it a `Double`, as a Payload does.

## What is refused

| Shape | What to do |
|---|---|
| `observe` with lineage | Turn lineage off, or run the pipeline itself |
| A Hook on a nested pipeline | Add it to the outer pipeline |
| A plain `Pipeline`, or a pipeline with settings or members | Write a class that adds its steps |
| A setting that is not a literal or a constant | Write it as one |
| A step with a `var`, or with a list, a map or an array that can change | Keep what a run changes in the Payload |
| A step with another supertype, type parameters or two constructors | Write the step as one class |
| A variable of the program, or an object with one | Use a constant |
| A key that is not a literal, a constant (`TOTAL`, `Keys.TOTAL`) or a setting | Write the key, or give it as a setting |
| A key that is a constant whose name the method also gives to a local value | Give one another name |
| A name that means two things in two files that the module uses | Give one another name |
| A constant, function or type with a name that the module uses (`State`, `run`, `Exception`...) | Give it another name |
| A pipeline with more than 244 keys | Nest the data of some keys in a map |
| `payload.copy()` that no name keeps | Write `val draft = payload.copy()` |
| A merge of a Payload from elsewhere | Merge a copy, or `Payload("key" to value)` |
| Another method of the Payload (`traceId`, `lineage`...), or the Payload given to other code (`with(payload)`, `payload.apply`) | Use only get, has, insert, remove, merge, copy and toDict. A method of the step itself can take the Payload |
| A chain of writes, or a write in an expression | Write one key in each statement |
| An extension of the Payload | Give the Payload as a parameter |
| A step for a type of your own (`FilterOf<Order>`) | It has a class already |
| A step with no source in the paths | Give the file of each step |

The tests for the refusals are in
[CompileTest.kt](src/test/kotlin/codeupipe/compile/CompileTest.kt).

## The Payload as a whole

`toDict`, `copy` and `merge` compile.

- When a step calls `toDict`, the data has one more property, `cupOther`, for
  the keys that no step names. Give them there to have them in the map.
- A property has one type. A key that the steps only write takes the type that
  they write, so the caller cannot give it a value of another type.

## What the compiled code does not have

- **Lineage**, and a **Payload**: the caller gives and gets the data class.
- **A State object on the pipeline.** You give the `State` to `runObserved`.

## Limits

The paths can be directories. A directory whose name starts with `.`, the
`build` directory of a Gradle project and a link to a directory are not read.

The compiler reads Kotlin with
[codeupipe-syntax-kt](../codeupipe-syntax-kt/README.md), not with the Kotlin
compiler: a type that its text does not show is an `Any?`. An error in the
Kotlin of a step is found when the module is built.

## How fast

The pricing fixture without its Tap, which prints (Java 21, on a small Linux
container):

| | time |
|---|---|
| `Pipeline.run`, with the Payload made | about 240 ns |
| Compiled `run`, with the data made | about 15 ns |

The more a step does, the less the pipeline costs next to it: with steps of
real work the gain is small.

## How it is checked

- [SameOutputTest.kt](src/test/kotlin/codeupipe/compile/SameOutputTest.kt): the
  modules of `src/test/expected/` give the output, errors, State and Hook
  events of the pipelines that they come from.
- [CompileTest.kt](src/test/kotlin/codeupipe/compile/CompileTest.kt): the
  compiler writes those modules (`UPDATE_EXPECTED=1` writes them again), and
  refuses the shapes above.
- `python conformance/run.py kotlin:static` compiles each shared case and
  judges the plain code.

## License

Apache License 2.0.
