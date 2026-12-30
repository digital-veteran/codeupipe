# Kotlin

The packages are [codeupipe-kt](../../packages/codeupipe-kt/README.md) and
[codeupipe-lint-kt](../../packages/codeupipe-lint-kt/README.md). They need Java
17 and Gradle 8. The Kotlin code of this repository is one Gradle build, at the
root. There is no compiler for Kotlin yet.

## The runtime ([API.md](../API.md), "Runtimes")

| | Kotlin |
|---|---|
| Package | `packages/codeupipe-kt`: for the JVM, in the package `codeupipe` |
| Names | camelCase, as TypeScript |
| Run | `run(p)` is sync, `runAsync(p)` is a `suspend` function. Each takes the caller's State too |
| Absent | `get` gives null, for an absent key and for a null value; `has` tells them apart |
| Label of a step | The name of the step's class, without its package |
| Linter | `packages/codeupipe-lint-kt` |
| A type of your own | A type with `PipelineData<Order>`, then `PipelineOf<Order>`, `FilterOf<Order>` |

- **Sync and async in one Pipeline.** `AsyncFilter`, `AsyncTap` and
  `AsyncHook` have `suspend` methods. `run` refuses them before a step runs.
  A Predicate is sync, as in Rust.
- **Refused when added, at compile time.** A step has the type of its role, so
  a lambda is not a step and the arguments of `addValve` are in one order only.
- **Numbers.** A value is null, a Boolean, a Double, a String, a List or a
  Map. A number of another type becomes a Double.
- **A failure is an Exception.** An `Error` of the JVM is not caught. The
  cancel of a coroutine ends the run and is not a failure of a step.

## The targets

| Target | How it runs |
|---|---|
| `kotlin:run` | `run` of the runtime. Gradle builds the runner |
| `kotlin:run_async` | `runAsync`, with async steps and sync steps in turn |

The first build downloads the Kotlin plugin of Gradle. After that, a target
runs offline. With no arguments, `run.py` leaves them out when the machine has
no `gradle` or `java`.

- **kotlin:run**: 45 pass, 0 fail, 9 unsupported
- **kotlin:run_async**: 51 pass, 0 fail, 3 unsupported

These are the numbers of Rust. Each does not play the cases that need
the other kind of run.
