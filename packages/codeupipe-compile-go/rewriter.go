// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"sort"
	"strings"
)

// rewriter writes a node of a step method again for the plain struct. It
// changes the uses of the Payload and of the settings, and keeps the rest of
// the text as it is.
type rewriter struct {
	writer   *stepWriter
	unit     *StepUnit
	payload  types.Object // the Payload parameter, or nil
	receiver types.Object // the step itself, or nil
	writes   bool         // false for a Predicate and a Tap
	failed   error
}

type edit struct {
	from, to token.Pos
	text     string
}

// render gives the text of node with its edits.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) render(node ast.Node) (string, error) {
	var edits []edit
	ast.Inspect(node, func(child ast.Node) bool {
		if child == nil || r.failed != nil {
			return false
		}
		text, changed := r.change(child)
		if changed {
			edits = append(edits, edit{child.Pos(), child.End(), text})
		}
		return !changed
	})
	if r.failed != nil {
		return "", r.failed
	}
	sort.Slice(edits, func(i, j int) bool { return edits[i].from < edits[j].from })
	var out strings.Builder
	at := node.Pos()
	for _, e := range edits {
		out.WriteString(r.writer.source(at, e.from))
		out.WriteString(e.text)
		at = e.to
	}
	out.WriteString(r.writer.source(at, node.End()))
	return out.String(), nil
}

// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) refuse(at ast.Node, format string, args ...any) (string, bool) {
	if r.failed == nil {
		r.failed = refuse(r.writer.run.Fset, at.Pos(), format, args...)
	}
	return "", true
}

// change gives the new text of a node, when it has one.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) change(node ast.Node) (string, bool) {
	switch node := node.(type) {
	case *ast.ExprStmt:
		if call, method := r.payloadCall(node.X); method == "Insert" || method == "Remove" {
			return r.write(call, method)
		}
	case *ast.CallExpr:
		call, method := r.payloadCall(node)
		switch method {
		case "Get", "Has":
			key := r.key(call.Args[0])
			if key == nil {
				return "", true
			}
			if method == "Has" {
				return r.name(r.payload) + "." + key.Field + ".Set", true
			}
			return r.name(r.payload) + "." + key.Field + ".Any()", true
		case "Insert", "Remove":
			return r.refuse(node, "write one key in each statement: `payload.%s(..)` alone, not in a chain", method)
		case "":
		default:
			return r.refuse(node, "`payload.%s` is not in plain data. Use the Payload only through Get, Has, Insert and Remove", method)
		}
	case *ast.TypeAssertExpr:
		r.assertion(node)
	case *ast.TypeSwitchStmt:
		r.typeSwitch(node)
	case *ast.AssignStmt:
		for _, target := range node.Lhs {
			r.notASettingWrite(target)
		}
	case *ast.IncDecStmt:
		r.notASettingWrite(node.X)
	case *ast.UnaryExpr:
		if node.Op == token.AND {
			r.notASettingWrite(node.X)
		}
	case *ast.SelectorExpr:
		return r.selector(node)
	case *ast.Ident:
		return r.identifier(node)
	}
	return "", false
}

// payloadCall gives the method, when expr is a call on the Payload.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) payloadCall(expr ast.Expr) (*ast.CallExpr, string) {
	call, ok := expr.(*ast.CallExpr)
	if !ok {
		return nil, ""
	}
	selector, ok := call.Fun.(*ast.SelectorExpr)
	if !ok {
		return nil, ""
	}
	name, ok := selector.X.(*ast.Ident)
	if !ok || r.payload == nil || r.writer.run.Info.Uses[name] != r.payload {
		return nil, ""
	}
	return call, selector.Sel.Name
}

func (r *rewriter) name(found types.Object) string { return found.Name() }

// write writes payload.Insert(key, value) or payload.Remove(key).
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) write(call *ast.CallExpr, method string) (string, bool) {
	if !r.writes {
		return r.refuse(call, "a Predicate and a Tap only read the Payload. Write in a Filter")
	}
	key := r.key(call.Args[0])
	if key == nil {
		return "", true
	}
	field := r.name(r.payload) + "." + key.Field
	if method == "Remove" {
		return field + " = Opt[" + key.Type + "]{}", true
	}
	found := r.writer.run.Info.Types[call.Args[1]].Type
	if found == nil {
		found = types.Typ[types.Invalid]
	}
	found = types.Default(found)
	// The argument of Insert is an `any`, so ask for the type of the value
	// that was given.
	if setting, ok := r.setting(call.Args[1]); ok {
		found = r.typeOf(setting.Type)
		if _, isInterface := found.Underlying().(*types.Interface); isInterface && setting.Value != nil {
			found = types.Default(r.writer.run.Info.Types[setting.Value].Type)
		}
	}
	if r.writer.typing {
		key.see(found)
	}
	value, err := r.render(call.Args[1])
	if err != nil {
		return "", true
	}
	basic, isBasic := found.(*types.Basic)
	switch {
	case key.Type == "float64" && (!isBasic || basic.Kind() != types.Float64):
		value = "float64(" + value + ")"
	case key.Type == "any" && (!isBasic || basic.Kind() != types.Float64 && basic.Kind() != types.String && basic.Kind() != types.Bool):
		value = "cupNumber(" + value + ")"
	}
	return field + " = Some[" + key.Type + "](" + value + ")", true
}

// key gives the key that expr names: a constant, or a setting that is one.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) key(expr ast.Expr) *Key {
	found := r.writer.run.Info.Types[expr].Value
	if setting, ok := r.setting(expr); ok {
		found = constant.MakeString("")
		if setting.Value != nil {
			found = r.writer.run.Info.Types[setting.Value].Value
		}
	}
	if found == nil || found.Kind() != constant.String {
		r.refuse(expr, "the key is not text in the code. Write the key, or give it as a setting")
		return nil
	}
	return r.writer.run.Keys.of(constant.StringVal(found))
}

// assertion records what type a read of a key asserts.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) assertion(node *ast.TypeAssertExpr) {
	if node.Type == nil || !r.writer.typing {
		return
	}
	if call, method := r.payloadCall(node.X); method == "Get" {
		if key := r.key(call.Args[0]); key != nil {
			key.see(r.typeOf(node.Type))
		}
	}
}

// typeSwitch: a key that is switched on by type holds any value.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) typeSwitch(node *ast.TypeSwitchStmt) {
	ast.Inspect(node.Assign, func(child ast.Node) bool {
		if assert, ok := child.(*ast.TypeAssertExpr); ok && r.writer.typing {
			if call, method := r.payloadCall(assert.X); method == "Get" {
				if key := r.key(call.Args[0]); key != nil {
					key.Type = "any"
				}
			}
		}
		return true
	})
}

// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) typeOf(expr ast.Expr) types.Type {
	if found := r.writer.run.Info.Types[expr].Type; found != nil {
		return found
	}
	return types.Typ[types.Invalid]
}

// setting gives the setting, when expr is `step.Field`.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) setting(expr ast.Expr) (Setting, bool) {
	selector, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return Setting{}, false
	}
	name, ok := selector.X.(*ast.Ident)
	if !ok || r.receiver == nil || r.writer.run.Info.Uses[name] != r.receiver {
		return Setting{}, false
	}
	setting, found := r.unit.Settings[selector.Sel.Name]
	return setting, found
}

// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) notASettingWrite(target ast.Expr) {
	for {
		if _, ok := r.setting(target); ok {
			r.refuse(target, "a step does not change its settings. Keep what a run changes in the Payload")
			return
		}
		switch inner := target.(type) {
		case *ast.IndexExpr:
			target = inner.X
		case *ast.SelectorExpr:
			target = inner.X
		default:
			return
		}
	}
}

// selector writes a setting as its variable, and keeps the imports.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) selector(node *ast.SelectorExpr) (string, bool) {
	if setting, ok := r.setting(node); ok {
		return r.literal(node.Sel.Name, setting), true
	}
	if name, ok := node.X.(*ast.Ident); ok {
		if imported, ok := r.writer.run.Info.Uses[name].(*types.PkgName); ok {
			path := imported.Imported().Path()
			if path == runtimePath {
				return r.refuse(node, "`%s.%s` is part of codeupipe, which the plain code does not have", name.Name, node.Sel.Name)
			}
			r.writer.uses.Imports[path] = name.Name
			return "", false
		}
	}
	return "", false
}

// identifier keeps the declarations of the package that the step uses, and
// refuses the step or the Payload given to other code.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) identifier(node *ast.Ident) (string, bool) {
	found := r.writer.run.Info.Uses[node]
	if found == nil {
		return "", false
	}
	if found == r.payload {
		return r.refuse(node, "the Payload given to other code is not in plain data. Use it only through Get, Has, Insert and Remove")
	}
	if found == r.receiver {
		return r.refuse(node, "the step uses itself in a way other than its settings. Put the code of the step in its method")
	}
	if !r.writer.ofPackage(found) {
		return "", false
	}
	if _, variable := found.(*types.Var); variable {
		return r.refuse(node, "`%s` is a variable of the package, which the plain code would not share. Use a constant", node.Name)
	}
	r.writer.uses.object(found)
	return "", false
}

// copyType writes a type expression of the source, and keeps what it uses.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) copyType(expr ast.Expr) string {
	text, err := r.render(expr)
	if err != nil && r.failed == nil {
		r.failed = err
	}
	return text
}

// literal writes a setting as a variable of the module. It is not written in
// place: Go computes with a constant in another way than with a field, so
// that 1/f.Count with a Count of 0 would not build. A list or a map is then
// also the same one at each run, as with the step of the pipeline.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) literal(field string, setting Setting) string {
	name := "cup" + r.unit.Name + field
	declaration := "var " + name + " " + r.copyType(setting.Type)
	if setting.Value != nil {
		outer := &rewriter{writer: r.writer, unit: r.unit}
		value, err := outer.render(setting.Value)
		if err != nil {
			r.failed = err
			return ""
		}
		declaration += " = " + value
	}
	r.writer.uses.variable(name, declaration)
	return name
}
