// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"fmt"
	"go/token"
)

// Refusal says why a pipeline cannot be written as plain code, and where.
type Refusal struct {
	Place   string // file:line:column, or "" when there is none
	Message string
}

// cup: allow-plain the error interface of Go
func (r *Refusal) Error() string {
	if r.Place == "" {
		return r.Message
	}
	return r.Place + "  " + r.Message
}

// cup: allow-plain a value that the steps make when they refuse
func refuse(fset *token.FileSet, at token.Pos, format string, args ...any) *Refusal {
	refusal := &Refusal{Message: fmt.Sprintf(format, args...)}
	if fset != nil && at.IsValid() {
		refusal.Place = fset.Position(at).String()
	}
	return refusal
}
