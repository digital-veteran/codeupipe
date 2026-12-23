// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"context"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// Compile writes the pipeline with the type name pipeline, from the Go files
// under paths, as the plain Go of a package with the name pkg. A pipeline
// that cannot be compiled gives a *Refusal.
// cup: allow-plain the public entry of the compiler: it runs the pipeline
func Compile(paths []string, pipeline, pkg string) (string, error) {
	steps := codeupipe.NewNamedPipelineOf[*CompileRun](CompilePipeline{})
	out, err := steps.Run(context.Background(), &CompileRun{Paths: paths, Pipeline: pipeline, Package: pkg})
	if err != nil {
		return "", err
	}
	return out.Module, nil
}
