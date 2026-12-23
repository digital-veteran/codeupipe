<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# codeupipe-compile for Go

Writes a codeupipe pipeline in Go as plain Go: a struct with one field for
each key that the steps use, and one function for each step, with no
codeupipe. It reads the source and does not run it.

**The rule: code that compiles gives the same output as the pipeline. A
pipeline for which the compiler cannot keep that rule is refused, with the
place named.** A pipeline that compiles and then behaves in a different way
is a bug.

The compiler is a codeupipe pipeline
([compile_pipeline.go](compile_pipeline.go)) and uses only Go's standard
library (`go/parser`, `go/types`, `go/format`). The version is below 1.0: the
package is not stable yet. Run it from this directory:

```bash
go run ./codeupipe-compile tests/fixtures/pricing PricingPipeline
```

Add `--out <folder>/<file>.go` to write a file. The paths are the files (or
directories) of the pipeline and its steps, all of one package; the last
argument is the name of the pipeline type. With no `--out`, the code goes to
stdout. `--package` names the package of the output; the default is the name
of the output's folder. Exit code: **0** the code is written, **1** the
pipeline is refused, **2** the command could not run. Nothing is written on 1
or 2.

## What you get

```go
type PricingData struct {
	Price Opt[float64] // The key "price".
	Qty   Opt[float64]
	Bulk  Opt[bool]
}

data := PricingData{Price: Some(100.0), Qty: Some(12.0)}
out, err := Run(ctx, data)
```

`Run` takes the struct and returns a new one; the caller's is not changed.
`RunObserved(ctx, data, &state, observers...)` is the same run, with the
executed and skipped steps and the Tap errors in `state`, the time of each
step when `state.Timing` is set, and each `Observer` told what a Hook is
told. See [tests/expected/](tests/expected/).

## What compiles

| Shape | Plain form |
|---|---|
| `AddSteps` of a pipeline type | `Run`. It only adds steps (a `name := value` is allowed) |
| Filter, Predicate, Tap | A function on the struct, with the body of the method |
| `AddPipeline(codeupipe.NewNamedPipeline(T{}))` | One function that calls the steps of `T` |
| A step made as `T{}`, `T{Field: literal}` or `&T{...}` | Each field is a variable of the module |
| `payload.Get(K)` | `payload.K.Any()`, so each type assertion and type switch works as it does on a Payload |
| `payload.Has(K)`, `Insert`, `Remove` | The field |
| `UseHook(H{})` on the outer pipeline | `SourceHooks`, and `RunObserved` only: there is no `Run`, so a Hook is not lost unseen |
| `Requires()`, `Ensures()` | `if !condition { return .. }`, see [Step contracts](#step-contracts) |
| Constants, functions and types of the package that a step uses | Copied into the module |
| Imports that a step uses | The same imports |

**The type of a key.** A key is `float64`, `bool` or `string` when each write
and each type assertion shows that one type. Each other key is `any`: a list,
a map, null, two types, a named type, or a key that is only tested or passed
on. Each field is an `Opt`, because a Payload can lack a key.

## Step contracts

The module checks the step contracts of the pipeline and its steps, at the same
places as the live run.

- **A `KeyPredicate` is a test of the field.** Each other condition is a function. A
  step with a step contract gets one more function, which makes the checks around the
  step. See [tests/expected/checked](tests/expected/checked/checked.go).
- **The error is `*StepContractError`**, a type of the module, with the same text,
  `Step`, `Side` and `Condition`. Only a pipeline that has a step contract gets this
  code.
- **A condition does not give a key its type.** The steps do. When the steps make a
  key a number, the field is an `Opt[float64]`, and a `KeyPredicate` for a number asks
  only if it is there. A key that a condition reads as another type is `any`.
- **The list is written in the method:** `return []codeupipe.Predicate{T{..}, ..}`. A
  field is a literal, or a setting of the step (`f.Key`).

## What is refused

| Shape | What to do |
|---|---|
| `Observe` with lineage | Turn lineage off, or run the pipeline itself |
| A Hook on a nested pipeline | Add it to the outer pipeline |
| A step made by a constructor, or a setting that is not a literal | Make it as `T{Field: literal}` |
| A setting of an embedded type | Give the step fields of its own |
| A step that writes its settings, or uses itself in another way | Keep what a run changes in the Payload |
| A variable of the package | Use a constant |
| A key that is not a constant or a setting | Write the key, or give it as a setting |
| `payload.Copy()` that no name keeps | Write `copied := payload.Copy()` |
| A merge of a Payload from elsewhere | Merge a copy, or `codeupipe.NewPayload(map[string]any{..})` |
| Another method of the Payload (`TraceID`, `Lineage`...), or the Payload given to other code | Use only Get, Has, Insert, Remove, Merge, Copy and ToDict |
| A chain of writes | Write one key in each statement |
| `Insert` or `Remove` in a Predicate or a Tap | Write in a Filter |
| A step contract that is not such a list, or that comes from an embedded type | Write the list in the method of the step |
| A step contract that the runtime refuses, such as `Ensures` on a Tap | As the message says |
| A step with no source in the paths | Give the file of each step |

The tests for the refusals are in [compile_test.go](compile_test.go).

## The Payload as a whole

`ToDict`, `Copy` and `Merge` compile.

- When a step calls `ToDict`, the struct has one more field, `CupOther`, for
  the keys that no step names. Give them there to have them in the map.
- A field has one type. A key that the steps only write takes the type that
  they write, so the caller cannot give it a value of another type.

## What the compiled code does not have

- **Lineage**, and a **Payload**: the caller gives and gets the struct.
- **Your `Hook` types.** Write what a Hook does as an `Observer`, which reads
  the struct.
- **A State object on the pipeline.** You give the `State` to `RunObserved`.

## How fast

`go test -run XXX -bench . -benchmem .` (the pricing fixture, on a 2-core
Linux container):

| | time | allocations |
|---|---|---|
| `Pipeline.Run` | about 440 ns | 6 |
| Compiled `Run` | about 30 ns | 0 |

The more a step does, the less the pipeline costs next to it: with steps of
real work the gain is small.

## How it is checked

- [same_output_test.go](same_output_test.go): the modules of
  `tests/expected/` give the output, errors, State and Hook events of the
  pipelines that they come from.
- [step_contract_test.go](step_contract_test.go): a pipeline with step contracts on
  each kind of step gives the errors, the State and the Hook calls of the live run.
- [compile_test.go](compile_test.go): the compiler writes those modules
  (`UPDATE_EXPECTED=1` writes them again), and refuses the shapes above.
- `python conformance/run.py go:static` compiles each shared case and judges
  the plain code.

## License

Apache License 2.0.
