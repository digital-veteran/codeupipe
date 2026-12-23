// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"context"
	"go/format"
)

// EmitModuleFilter writes the package: the struct, the step functions, what
// they use from their package, Run and RunObserved.
//
// Reads Plan, Keys, Funcs and Uses. Writes Module.
type EmitModuleFilter struct{}

func (EmitModuleFilter) Call(ctx context.Context, run *CompileRun) error {
	module, err := (&moduleWriter{run: run}).write()
	if err != nil {
		return err
	}
	formatted, err := format.Source([]byte(module))
	if err != nil {
		return &Refusal{Message: "the compiler wrote code that does not parse, which is a bug: " + err.Error()}
	}
	run.Module = string(formatted)
	return nil
}
