package codeupipecompile

import "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"

// CompilePipeline is the compiler, as a codeupipe pipeline.
type CompilePipeline struct{}

func (CompilePipeline) AddSteps(pipeline *codeupipe.PipelineOf[*CompileRun]) {
	pipeline.AddFilter(ReadSourcesFilter{})     // paths to syntax trees
	pipeline.AddFilter(CheckTypesFilter{})      // the type of each expression
	pipeline.AddFilter(ResolvePipelineFilter{}) // AddSteps to the plan of steps
	pipeline.AddFilter(TypeKeysFilter{})        // each key to the type of its field
	pipeline.AddFilter(LowerStepsFilter{})      // each step to a plain function
	pipeline.AddFilter(EmitModuleFilter{})      // the package
}
