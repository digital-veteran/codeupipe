// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/token"
)

type stepKind int

const (
	filterStep stepKind = iota
	valveStep
	tapStep
	nestedStep
)

// PlannedStep is one step of a pipeline, as AddSteps adds it.
type PlannedStep struct {
	Kind   stepKind
	Label  string
	Unit   *StepUnit     // the Filter or the Tap, and the Filter of a Valve
	When   *StepUnit     // the Predicate of a Valve
	Nested *PipelinePlan // the steps of a nested pipeline
	Func   string        // the name of its function

	Contract *Contract // of the Filter or the Tap
}

// PipelinePlan is the steps of one pipeline.
type PipelinePlan struct {
	Type  string
	Steps []*PlannedStep
	Hooks []string // the labels of the Hooks of the outer pipeline
	uses  map[string]int

	Contract *Contract
}

// StepUnit is one Filter, Predicate or Tap with its settings.
type StepUnit struct {
	Type     string
	Method   *ast.FuncDecl
	Settings map[string]Setting // by field name
	At       token.Pos
	Name     string // a short name, unique in the module

	// A Predicate has these too.
	Key   *KeyTest // for a codeupipe.KeyPredicate, which has no Method
	Asks  bool     // it is a condition of a step contract
	Title string   // the name of the condition in an error
	Ask   string   // the code that asks it
}

// Setting is the value of one field of a step.
type Setting struct {
	Type  ast.Expr // the declared type of the field
	Value ast.Expr // nil for the zero value

	// For a condition: the step whose setting it is, and the name there.
	Of    *StepUnit
	Field string
}

// label gives the label of the next step with the name base: the second use
// is "base#2".
// cup: allow-plain the numbering of the labels, as the runtime does it
func (p *PipelinePlan) label(base string) string {
	if p.uses == nil {
		p.uses = map[string]int{}
	}
	p.uses[base]++
	return numbered(base, p.uses[base])
}
