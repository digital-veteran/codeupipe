// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import "context"

// ResolvePipelineFilter reads the AddSteps of the pipeline, and of each
// pipeline nested in it, into a plan. It does not run AddSteps.
//
// Reads Pipeline, Decls and Info. Writes Plan.
type ResolvePipelineFilter struct{}

func (ResolvePipelineFilter) Call(ctx context.Context, run *CompileRun) error {
	resolver := &resolver{run: run, seen: map[string]bool{}}
	plan, err := resolver.pipeline(run.Pipeline, true)
	if err != nil {
		return err
	}
	run.Plan = plan
	return nil
}
