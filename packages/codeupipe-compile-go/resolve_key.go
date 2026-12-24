// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/constant"
	"go/token"
)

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
