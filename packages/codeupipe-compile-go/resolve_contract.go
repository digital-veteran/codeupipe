// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
)

const conditionsForm = "`%s.%s` only gives its conditions: `return []codeupipe.Predicate{T{Field: literal}, ..}`"

// contract reads Requires and Ensures of a Filter, a Tap or a named pipeline.
// made is how the step is made, or nil for the outer pipeline. owner is the
// step with its settings, or nil for a pipeline.
//
// What the runtime refuses, or what cannot be read, is refused: a check is
// never left out.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) contract(name string, made ast.Expr, owner *StepUnit, isTap bool) (*Contract, error) {
	contract := &Contract{}
	for _, side := range []string{"Requires", "Ensures"} {
		method := r.run.Decls.Methods[name][side]
		if method == nil {
			if err := r.embedded(name, side); err != nil {
				return nil, err
			}
			continue
		}
		if isTap && side == "Ensures" {
			return nil, refuse(r.run.Fset, method.Pos(), "`%s` is a Tap, and a Tap has no Ensures", name)
		}
		if !r.givesPredicates(method) {
			return nil, refuse(r.run.Fset, method.Pos(), "write it as `%s() []codeupipe.Predicate`", side)
		}
		_, byPointer := method.Recv.List[0].Type.(*ast.StarExpr)
		if _, isPointer := made.(*ast.UnaryExpr); made != nil && byPointer && !isPointer {
			return nil, refuse(r.run.Fset, made.Pos(), "`%s.%s` has a pointer receiver. Add `&%s{}`", name, side, name)
		}
		found, err := r.conditions(name, method, owner)
		if err != nil {
			return nil, err
		}
		if side == "Requires" {
			contract.Requires = found
		} else {
			contract.Ensures = found
		}
	}
	if len(contract.Requires) == 0 && len(contract.Ensures) == 0 {
		return nil, nil
	}
	return contract, nil
}

// embedded refuses a type that has the method from a type that it embeds,
// and a type for which that cannot be known.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) embedded(name, side string) error {
	declared := r.run.Scope.Scope().Lookup(name)
	if declared == nil {
		return nil
	}
	if found, _, _ := types.LookupFieldOrMethod(declared.Type(), true, r.run.Scope, side); found != nil {
		if _, isMethod := found.(*types.Func); isMethod {
			return refuse(r.run.Fset, declared.Pos(), "`%s` has %s from a type that it embeds. Write the method on `%s`", name, side, name)
		}
	}
	fields, ok := declared.Type().Underlying().(*types.Struct)
	for i := 0; ok && i < fields.NumFields(); i++ {
		field := fields.Field(i)
		if field.Embedded() && field.Type().Underlying() == types.Typ[types.Invalid] {
			return refuse(r.run.Fset, field.Pos(), "`%s` embeds a type that is not in the paths, which can have a step contract", name)
		}
	}
	return nil
}

// givesPredicates is true for a method that the runtime reads.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) givesPredicates(method *ast.FuncDecl) bool {
	found, ok := r.run.Info.Defs[method.Name].(*types.Func)
	if !ok || method.Body == nil {
		return false
	}
	signature := found.Type().(*types.Signature)
	return signature.Params().Len() == 0 && signature.Results().Len() == 1 &&
		signature.Results().At(0).Type().String() == "[]"+runtimePath+".Predicate"
}

// conditions reads the list that the method returns.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) conditions(name string, method *ast.FuncDecl, owner *StepUnit) ([]*StepUnit, error) {
	bad := refuse(r.run.Fset, method.Pos(), conditionsForm, name, method.Name.Name)
	if len(method.Body.List) != 1 {
		return nil, bad
	}
	given, ok := method.Body.List[0].(*ast.ReturnStmt)
	if !ok || len(given.Results) != 1 {
		return nil, bad
	}
	if r.run.Info.Types[given.Results[0]].IsNil() {
		return nil, nil
	}
	list, ok := given.Results[0].(*ast.CompositeLit)
	if !ok {
		return nil, bad
	}
	var receiver types.Object
	if names := method.Recv.List[0].Names; len(names) > 0 {
		receiver = r.run.Info.Defs[names[0]]
	}
	uses := map[string]int{}
	var units []*StepUnit
	for _, element := range list.Elts {
		if _, indexed := element.(*ast.KeyValueExpr); indexed {
			return nil, bad
		}
		unit, err := r.unitOf(element, "Test", owner, receiver)
		if err != nil {
			return nil, err
		}
		unit.Asks = true
		if unit.Key != nil {
			unit.Title = unit.Key.title()
		} else {
			uses[unit.Type]++
			unit.Title = numbered(unit.Type, uses[unit.Type])
		}
		units = append(units, unit)
	}
	return units, nil
}

// given gives the setting of owner that value names, as in
// `KeyPredicate{Key: f.Key}` in a method of the step f.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) given(value ast.Expr, owner *StepUnit, receiver types.Object) (Setting, bool) {
	selector, ok := value.(*ast.SelectorExpr)
	if !ok || owner == nil || receiver == nil {
		return Setting{}, false
	}
	name, ok := selector.X.(*ast.Ident)
	if !ok || r.run.Info.Uses[name] != receiver {
		return Setting{}, false
	}
	setting, ok := owner.Settings[selector.Sel.Name]
	return Setting{Value: setting.Value, Of: owner, Field: selector.Sel.Name}, ok
}

// isKeyPredicate is true for a codeupipe.KeyPredicate{..}.
func (r *resolver) isKeyPredicate(literal *ast.CompositeLit) bool {
	found := r.run.Info.Types[literal].Type
	return found != nil && found.String() == runtimePath+".KeyPredicate"
}

// keyTest reads the settings of a codeupipe.KeyPredicate.
// cup: allow-plain part of ResolvePipelineFilter
func (r *resolver) keyTest(unit *StepUnit, at token.Pos) (*KeyTest, error) {
	test := &KeyTest{}
	if value := unit.Settings["Key"].Value; value != nil {
		found := r.run.Info.Types[value].Value
		if found == nil || found.Kind() != constant.String {
			return nil, refuse(r.run.Fset, at, "the key of a KeyPredicate is text in the code")
		}
		test.Name = constant.StringVal(found)
	}
	if value := unit.Settings["Type"].Value; value != nil {
		found := r.run.Info.Types[value].Value
		if found == nil {
			return nil, refuse(r.run.Fset, at, "the type of a KeyPredicate is a constant, such as codeupipe.KeyNumber")
		}
		number, exact := constant.Int64Val(constant.ToInt(found))
		if !exact || number < 0 || number >= int64(len(keyTypes)) {
			return nil, refuse(r.run.Fset, at, "a KeyPredicate has no type %s", found)
		}
		test.Type = keyTypes[number]
	}
	return test, nil
}
