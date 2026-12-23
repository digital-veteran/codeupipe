// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/types"
)

// unit reads how a step is made: `T{}`, `T{Field: literal}` or `&T{...}`.
func (r *resolver) unit(expr ast.Expr, method string) (*StepUnit, error) {
	return r.unitOf(expr, method, nil, nil)
}

// unitOf is unit for a condition of the step owner too, which can take a
// setting of the step, by the name receiver.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) unitOf(expr ast.Expr, method string, owner *StepUnit, receiver types.Object) (*StepUnit, error) {
	literal, name := r.composite(expr)
	if literal == nil || name == "" {
		return nil, refuse(r.run.Fset, expr.Pos(), "make each step as `T{}` or `T{Field: literal}`")
	}
	if r.isKeyPredicate(literal) {
		r.units++
		unit := &StepUnit{Type: name, Settings: map[string]Setting{"Key": {}, "Type": {}}, At: expr.Pos()}
		if err := r.settings(unit, literal, []string{"Key", "Type"}, owner, receiver); err != nil {
			return nil, err
		}
		test, err := r.keyTest(unit, expr.Pos())
		unit.Key = test
		return unit, err
	}
	spec := r.run.Decls.Types[name]
	declared := r.run.Decls.Methods[name][method]
	if spec == nil || declared == nil || declared.Body == nil {
		return nil, refuse(r.run.Fset, expr.Pos(), "no `%s` of `%s` in the paths. Give the file of each step", method, name)
	}
	r.units++
	unit := &StepUnit{Type: name, Method: declared, Settings: map[string]Setting{}, At: expr.Pos()}
	unit.Name = twoDigits(r.units) + name
	fields, ok := spec.Type.(*ast.StructType)
	if !ok {
		return unit, nil
	}
	var order []string
	for _, field := range fields.Fields.List {
		for _, fieldName := range field.Names {
			order = append(order, fieldName.Name)
			unit.Settings[fieldName.Name] = Setting{Type: field.Type}
		}
	}
	return unit, r.settings(unit, literal, order, owner, receiver)
}

// settings reads the fields of a composite literal into unit.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) settings(unit *StepUnit, literal *ast.CompositeLit, order []string, owner *StepUnit, receiver types.Object) error {
	for i, element := range literal.Elts {
		key, value := "", element
		if pair, ok := element.(*ast.KeyValueExpr); ok {
			key, value = pair.Key.(*ast.Ident).Name, pair.Value
		} else if i < len(order) {
			key = order[i]
		}
		from, isGiven := r.given(value, owner, receiver)
		if !isGiven && !r.isLiteral(value) {
			return refuse(r.run.Fset, value.Pos(), "give each setting as a literal, and compute in the method of the step")
		}
		setting, known := unit.Settings[key]
		if !known {
			return refuse(r.run.Fset, element.Pos(), "a setting of an embedded type is not compiled. Give `%s` fields of its own", unit.Type)
		}
		if isGiven {
			setting.Value, setting.Of, setting.Field = from.Value, from.Of, from.Field
		} else {
			setting.Value = value
		}
		unit.Settings[key] = setting
	}
	return nil
}

// isLiteral is true for a constant, nil, and a list or a map of literals.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) isLiteral(expr ast.Expr) bool {
	found := r.run.Info.Types[expr]
	if found.Value != nil || found.IsNil() {
		return true
	}
	switch expr := expr.(type) {
	case *ast.ParenExpr:
		return r.isLiteral(expr.X)
	case *ast.CompositeLit:
		for _, element := range expr.Elts {
			if pair, ok := element.(*ast.KeyValueExpr); ok {
				element = pair.Value
			}
			if !r.isLiteral(element) {
				return false
			}
		}
		return true
	case *ast.CallExpr: // a conversion, such as float64(1) or any("a")
		return len(expr.Args) == 1 && r.run.Info.Types[expr.Fun].IsType() && r.isLiteral(expr.Args[0])
	}
	return false
}
