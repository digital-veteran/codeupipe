// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import "context"

// LowerStepsFilter writes each step as a plain function on the struct: the
// body of its method, with each use of the Payload as a field and each
// setting as its literal.
//
// Reads Plan, Keys and Info. Writes Funcs and Uses.
type LowerStepsFilter struct{}

func (LowerStepsFilter) Call(ctx context.Context, run *CompileRun) error {
	writer := &stepWriter{run: run, uses: &ModuleUses{Imports: map[string]string{}}}
	funcs, err := writer.pipeline(run.Plan)
	if err != nil {
		return err
	}
	run.Funcs, run.Uses = funcs, writer.uses
	return nil
}
