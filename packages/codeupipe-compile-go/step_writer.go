// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/token"
	"go/types"
	"strings"
)

// stepWriter writes the functions of a plan. With typing, it is the first
// pass, which only finds the type of each key.
type stepWriter struct {
	run    *CompileRun
	uses   *ModuleUses
	typing bool
	funcs  []string
}

// cup: allow-plain part of LowerStepsFilter
func (w *stepWriter) pipeline(plan *PipelinePlan) ([]string, error) {
	if plan.Contract != nil {
		w.uses.Contract = true
		if err := w.conditions(plan.Contract.Requires); err != nil {
			return nil, err
		}
	}
	for _, step := range plan.Steps {
		if step.Kind == nestedStep {
			if _, err := w.pipeline(step.Nested); err != nil {
				return nil, err
			}
			w.nested(step)
			continue
		}
		if step.Kind == valveStep {
			if err := w.unit(step.When, false); err != nil {
				return nil, err
			}
		}
		if err := w.unit(step.Unit, step.Kind != tapStep); err != nil {
			return nil, err
		}
		step.Func = "cup" + step.Unit.Name
		if step.Contract != nil {
			if err := w.checked(step); err != nil {
				return nil, err
			}
		}
	}
	if plan.Contract != nil {
		if err := w.conditions(plan.Contract.Ensures); err != nil {
			return nil, err
		}
	}
	return w.funcs, nil
}

// nested writes the steps of a nested pipeline as one function. A Tap
// failure inside goes to the State of the inner run, which nothing reads.
// cup: allow-plain part of LowerStepsFilter
func (w *stepWriter) nested(step *PlannedStep) {
	step.Func = "cupNested" + twoDigits(len(w.funcs)+1) + step.Nested.Type
	data := dataName(w.run.Pipeline)
	body := "func " + step.Func + "(ctx context.Context, payload *" + data + ") error {\n"
	contract := step.Nested.Contract
	if contract != nil {
		body += checks(contract.Requires, step.Nested.Type, "requires", "return ", "")
	}
	for _, inner := range step.Nested.Steps {
		body += plainCall(inner, "return err")
	}
	if contract != nil {
		body += checks(contract.Ensures, step.Nested.Type, "ensures", "return ", "")
	}
	w.funcs = append(w.funcs, body+"return nil\n}")
}

// unit writes the method of one Filter, Predicate or Tap as a function.
// cup: allow-plain part of LowerStepsFilter
func (w *stepWriter) unit(unit *StepUnit, writes bool) error {
	if unit.Key != nil {
		unit.Ask = w.ask(unit.Key)
		return nil
	}
	unit.Ask = "cup" + unit.Name + "(ctx, payload)"
	method := unit.Method
	var names []*ast.Ident
	var kinds []ast.Expr
	for _, field := range method.Type.Params.List {
		if len(field.Names) == 0 {
			names, kinds = append(names, nil), append(kinds, field.Type)
		}
		for _, name := range field.Names {
			names, kinds = append(names, name), append(kinds, field.Type)
		}
	}
	if len(kinds) != 2 || method.Type.Results == nil {
		return refuse(w.run.Fset, method.Pos(), "`%s.%s` takes a context and the Payload", unit.Type, method.Name.Name)
	}
	rewriter := &rewriter{writer: w, unit: unit, writes: writes}
	if names[1] != nil {
		rewriter.payload = w.run.Info.Defs[names[1]]
	}
	if len(method.Recv.List[0].Names) > 0 {
		rewriter.receiver = w.run.Info.Defs[method.Recv.List[0].Names[0]]
	}
	name := func(i int) string {
		if names[i] == nil {
			return "_"
		}
		return names[i].Name
	}
	body, err := rewriter.render(method.Body)
	if err != nil {
		return err
	}
	context := rewriter.copyType(kinds[0])
	signature := "func cup" + unit.Name + "(" + name(0) + " " + context + ", " + name(1) + " *" +
		dataName(w.run.Pipeline) + ") " +
		w.source(method.Type.Results.Pos(), method.Type.Results.End()) + " "
	w.funcs = append(w.funcs, signature+body)
	return rewriter.failed
}

// plainCall is the call of a step in a run that nothing watches. onError is
// what the caller does with a failure.
// cup: allow-plain a line of the module
func plainCall(step *PlannedStep, onError string) string {
	call := "if err := " + step.Func + "(ctx, payload); err != nil {\n" + onError + "\n}\n"
	switch step.Kind {
	case tapStep:
		return "_ = " + step.Func + "(ctx, payload)\n"
	case valveStep:
		return "if " + step.When.Ask + " {\n" + call + "}\n"
	}
	return call
}

// cup: allow-plain the name of the struct of the module
func dataName(pipeline string) string {
	if base := strings.TrimSuffix(pipeline, "Pipeline"); base != "" {
		return base + "Data"
	}
	return pipeline + "Data"
}

// source gives the text of a node, as it is in its file.
func (w *stepWriter) source(from, to token.Pos) string {
	start, end := w.run.Fset.PositionFor(from, false), w.run.Fset.PositionFor(to, false)
	return string(w.run.Sources[start.Filename][start.Offset:end.Offset])
}

func (w *stepWriter) ofPackage(found types.Object) bool {
	return found != nil && w.run.Scope != nil && found.Parent() == w.run.Scope.Scope()
}
