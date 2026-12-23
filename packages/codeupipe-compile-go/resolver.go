// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/token"
	"go/types"
)

// resolver follows the statements of AddSteps.
type resolver struct {
	run   *CompileRun
	seen  map[string]bool // the pipelines that are being read
	units int
}

const addStepsForm = "AddSteps only adds steps: pipeline.AddFilter, AddValve, AddTap, AddPipeline, " +
	"UseHook and Observe, and `name := value` for a value that one of them takes"

// pipeline reads the pipeline type name. made is how it is nested, or nil for
// the outer pipeline.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) pipeline(name string, made ast.Expr) (*PipelinePlan, error) {
	method := r.run.Decls.Methods[name]["AddSteps"]
	if method == nil || method.Body == nil {
		return nil, &Refusal{Message: "no `AddSteps` of a type `" + name + "` in the paths. Give the files of the pipeline"}
	}
	if r.seen[name] {
		return nil, refuse(r.run.Fset, method.Pos(), "`%s` is nested in itself", name)
	}
	r.seen[name] = true
	defer delete(r.seen, name)

	plan := &PipelinePlan{Type: name}
	locals := map[types.Object]ast.Expr{}
	for _, statement := range method.Body.List {
		if assign, ok := statement.(*ast.AssignStmt); ok && assign.Tok == token.DEFINE &&
			len(assign.Lhs) == 1 && len(assign.Rhs) == 1 {
			if local, ok := assign.Lhs[0].(*ast.Ident); ok {
				locals[r.run.Info.Defs[local]] = assign.Rhs[0]
				continue
			}
		}
		if err := r.add(plan, statement, locals, made == nil); err != nil {
			return nil, err
		}
	}
	contract, err := r.contract(name, made, nil, false)
	plan.Contract = contract
	return plan, err
}

// add reads one call on the pipeline.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) add(plan *PipelinePlan, statement ast.Stmt, locals map[types.Object]ast.Expr, outer bool) error {
	bad := refuse(r.run.Fset, statement.Pos(), addStepsForm)
	expression, ok := statement.(*ast.ExprStmt)
	if !ok {
		return bad
	}
	call, ok := expression.X.(*ast.CallExpr)
	if !ok {
		return bad
	}
	selector, ok := call.Fun.(*ast.SelectorExpr)
	if !ok || !r.isPipeline(selector.X) {
		return bad
	}
	args := make([]ast.Expr, len(call.Args))
	for i, arg := range call.Args {
		args[i] = r.local(arg, locals)
	}
	switch selector.Sel.Name {
	case "AddFilter", "AddTap":
		kind, method := filterStep, "Call"
		if selector.Sel.Name == "AddTap" {
			kind, method = tapStep, "Observe"
		}
		unit, err := r.unit(args[0], method)
		if err != nil {
			return err
		}
		contract, err := r.contract(unit.Type, args[0], unit, kind == tapStep)
		if err != nil {
			return err
		}
		plan.Steps = append(plan.Steps, &PlannedStep{Kind: kind, Label: plan.label(unit.Type), Unit: unit, Contract: contract})
	case "AddValve":
		when, err := r.unit(args[0], "Test")
		if err != nil {
			return err
		}
		unit, err := r.unit(args[1], "Call")
		if err != nil {
			return err
		}
		contract, err := r.contract(unit.Type, args[1], unit, false)
		if err != nil {
			return err
		}
		plan.Steps = append(plan.Steps, &PlannedStep{Kind: valveStep, Label: plan.label(unit.Type), Unit: unit, When: when, Contract: contract})
	case "AddPipeline":
		return r.nested(plan, args[0], locals)
	case "UseHook":
		if !outer {
			return refuse(r.run.Fset, statement.Pos(),
				"a Hook on a nested pipeline is not compiled. Add it to the outer pipeline")
		}
		_, name := r.composite(args[0])
		if name == "" {
			return refuse(r.run.Fset, statement.Pos(), "make the Hook as `T{}`, so that it has a name")
		}
		plan.Hooks = append(plan.Hooks, name)
	case "Observe":
		lineage := r.run.Info.Types[args[1]].Value
		if lineage == nil || lineage.String() != "false" {
			return refuse(r.run.Fset, statement.Pos(),
				"lineage is not compiled: there is no Payload to label. Turn lineage off, or run the pipeline itself")
		}
	default:
		return bad
	}
	return nil
}

func (r *resolver) isPipeline(expr ast.Expr) bool {
	found := r.run.Info.Types[expr].Type
	return found != nil && found.String() == "*"+runtimePath+".Pipeline"
}

// local gives the value of a `name := value` of AddSteps, or expr itself.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) local(expr ast.Expr, locals map[types.Object]ast.Expr) ast.Expr {
	if name, ok := expr.(*ast.Ident); ok {
		if value, found := locals[r.run.Info.Uses[name]]; found {
			return value
		}
	}
	return expr
}

// composite gives `T{...}` or `&T{...}` and the name T, for a type of the
// package or of another one.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) composite(expr ast.Expr) (*ast.CompositeLit, string) {
	if address, ok := expr.(*ast.UnaryExpr); ok && address.Op == token.AND {
		expr = address.X
	}
	literal, ok := expr.(*ast.CompositeLit)
	if !ok {
		return nil, ""
	}
	switch name := literal.Type.(type) {
	case *ast.Ident:
		return literal, name.Name
	case *ast.SelectorExpr:
		return literal, name.Sel.Name
	}
	return literal, ""
}

// nested reads AddPipeline(codeupipe.NewNamedPipeline(T{})). Its steps are
// one step of the outer pipeline, with the label T.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) nested(plan *PipelinePlan, expr ast.Expr, locals map[types.Object]ast.Expr) error {
	bad := refuse(r.run.Fset, expr.Pos(), "nest a pipeline as `codeupipe.NewNamedPipeline(T{})`")
	call, ok := expr.(*ast.CallExpr)
	if !ok || len(call.Args) != 1 {
		return bad
	}
	selector, ok := call.Fun.(*ast.SelectorExpr)
	if !ok || selector.Sel.Name != "NewNamedPipeline" {
		return bad
	}
	made := r.local(call.Args[0], locals)
	literal, name := r.composite(made)
	if name == "" || len(literal.Elts) != 0 {
		return bad
	}
	inner, err := r.pipeline(name, made)
	if err != nil {
		return err
	}
	plan.Steps = append(plan.Steps, &PlannedStep{Kind: nestedStep, Label: plan.label(name), Nested: inner})
	return nil
}
