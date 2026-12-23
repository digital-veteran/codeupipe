// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/token"
	"go/types"
)

// CompileRun is the data of the compiler pipeline.
type CompileRun struct {
	Paths    []string
	Pipeline string
	Package  string

	Fset    *token.FileSet
	Files   []*ast.File
	Sources map[string][]byte // by file name
	Info    *types.Info
	Scope   *types.Package
	Decls   *Declarations

	Plan  *PipelinePlan
	Keys  *Keys
	Uses  *ModuleUses
	Funcs []string // the step functions, in order

	Module string
}

// Copy gives a run that shares what was read and can set its own parts.
func (r *CompileRun) Copy() *CompileRun {
	copied := *r
	return &copied
}
