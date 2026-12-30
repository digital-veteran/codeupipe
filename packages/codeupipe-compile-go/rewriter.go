// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipecompile

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"sort"
	"strconv"
	"strings"
)

// operations is what a step can do with the Payload and still compile.
const operations = "Get, Has, Insert, Remove, Merge, Copy and ToDict"

// rewriter writes a node of a step method again for the plain struct. It
// changes the uses of the Payload and of the settings, and keeps the rest of
// the text as it is.
type rewriter struct {
	writer   *stepWriter
	unit     *StepUnit
	payload  types.Object // the Payload parameter, or nil
	receiver types.Object // the step itself, or nil
	writes   bool         // false for a Predicate and a Tap
	copies   map[types.Object]bool
	copying  map[*ast.CallExpr]bool // the Copy() calls that a name keeps
	selected map[*ast.Ident]bool    // the names after `package.`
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
		switch call, method := r.payloadCall(node.X); method {
		case "Insert", "Remove":
			return r.write(call, method)
		case "Merge":
			return r.merge(node, call)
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
				return receiver(call) + "." + key.Field + ".Set", true
			}
			return receiver(call) + "." + key.Field + ".Any()", true
		case "Insert", "Remove", "Merge":
			return r.refuse(node, "write one key in each statement: `payload.%s(..)` alone, not in a chain", method)
		case "ToDict":
			// The struct has a ToDict of its own.
			r.writer.uses.Snapshot = true
			return r.writer.source(node.Pos(), node.End()), true
		case "Copy":
			if !r.copying[call] {
				return r.refuse(node, "a copy of the Payload is kept in a name: write `copied := payload.Copy()`")
			}
			r.writer.uses.Copies = true
			return r.writer.source(node.Pos(), node.End()), true
		case "":
		default:
			return r.refuse(node, "`payload.%s` is not in plain data. Use the Payload only through %s", method, operations)
		}
	case *ast.TypeAssertExpr:
		r.assertion(node)
	case *ast.TypeSwitchStmt:
		r.typeSwitch(node)
	case *ast.AssignStmt:
		r.keepCopy(node)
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
	if !r.isPayload(selector.X) {
		return nil, ""
	}
	return call, selector.Sel.Name
}

// isPayload tells whether expr names the Payload parameter or a copy of it.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) isPayload(expr ast.Expr) bool {
	name, ok := expr.(*ast.Ident)
	if !ok {
		return false
	}
	found := r.writer.run.Info.Uses[name]
	return found != nil && (found == r.payload || r.copies[found])
}

// receiver gives the name that a call on the Payload is made on.
func receiver(call *ast.CallExpr) string {
	return call.Fun.(*ast.SelectorExpr).X.(*ast.Ident).Name
}

// keepCopy remembers the name in `name := payload.Copy()`, which is then used
// as the Payload is.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) keepCopy(node *ast.AssignStmt) {
	if len(node.Lhs) != len(node.Rhs) {
		return
	}
	for i, value := range node.Rhs {
		call, method := r.payloadCall(value)
		name, ok := node.Lhs[i].(*ast.Ident)
		if method != "Copy" || !ok || name.Name == "_" {
			continue
		}
		found := r.writer.run.Info.Defs[name]
		if found == nil {
			found = r.writer.run.Info.Uses[name]
		}
		if r.copies == nil {
			r.copies, r.copying = map[types.Object]bool{}, map[*ast.CallExpr]bool{}
		}
		r.copies[found], r.copying[call] = true, true
	}
}

// merge writes payload.Merge(copy) as it is, and a merge of a Payload made
// from a literal map as one write for each key, with every value made before
// the first write.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) merge(statement *ast.ExprStmt, call *ast.CallExpr) (string, bool) {
	if !r.writes && !r.copies[r.writer.run.Info.Uses[call.Fun.(*ast.SelectorExpr).X.(*ast.Ident)]] {
		return r.refuse(call, "a Predicate and a Tap only read the Payload. Write in a Filter")
	}
	if r.isPayload(call.Args[0]) {
		r.writer.uses.Merges = true
		return r.writer.source(statement.Pos(), statement.End()), true
	}
	pairs, ok := r.literalPairs(call.Args[0])
	if !ok {
		return r.refuse(call, "a merge of a Payload that the step did not make. Write payload.Merge(copied), or payload.Merge(codeupipe.NewPayload(map[string]any{..}))")
	}
	var names, values, writes []string
	for i, pair := range pairs {
		key := r.key(pair.Key)
		if key == nil {
			return "", true
		}
		name := "cup" + strconv.Itoa(i)
		value, err := r.render(pair.Value)
		if err != nil {
			return "", true
		}
		if value == "nil" {
			value = "any(nil)"
		}
		names, values = append(names, name), append(values, value)
		writes = append(writes, r.assign(receiver(call), key, pair.Value, name))
	}
	if len(pairs) == 0 {
		return "{\n}", true
	}
	return "{\n" + strings.Join(names, ", ") + " := " + strings.Join(values, ", ") + "\n" +
		strings.Join(writes, "\n") + "\n}", true
}

// literalPairs gives the pairs of codeupipe.NewPayload(map[string]any{..}).
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) literalPairs(expr ast.Expr) ([]*ast.KeyValueExpr, bool) {
	call, ok := expr.(*ast.CallExpr)
	if !ok || len(call.Args) != 1 {
		return nil, false
	}
	selector, ok := call.Fun.(*ast.SelectorExpr)
	if !ok || selector.Sel.Name != "NewPayload" {
		return nil, false
	}
	name, ok := selector.X.(*ast.Ident)
	if !ok {
		return nil, false
	}
	if imported, ok := r.writer.run.Info.Uses[name].(*types.PkgName); !ok || imported.Imported().Path() != runtimePath {
		return nil, false
	}
	if value := r.writer.run.Info.Types[call.Args[0]]; value.IsNil() {
		return nil, true
	}
	literal, ok := call.Args[0].(*ast.CompositeLit)
	if !ok {
		return nil, false
	}
	var pairs []*ast.KeyValueExpr
	for _, element := range literal.Elts {
		pair, ok := element.(*ast.KeyValueExpr)
		if !ok {
			return nil, false
		}
		pairs = append(pairs, pair)
	}
	return pairs, true
}

// write writes payload.Insert(key, value) or payload.Remove(key).
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) write(call *ast.CallExpr, method string) (string, bool) {
	if !r.writes && !r.copies[r.writer.run.Info.Uses[call.Fun.(*ast.SelectorExpr).X.(*ast.Ident)]] {
		return r.refuse(call, "a Predicate and a Tap only read the Payload. Write in a Filter")
	}
	key := r.key(call.Args[0])
	if key == nil {
		return "", true
	}
	if method == "Remove" {
		return receiver(call) + "." + key.Field + " = Opt[" + key.Type + "]{}", true
	}
	value, err := r.render(call.Args[1])
	if err != nil {
		return "", true
	}
	return r.assign(receiver(call), key, call.Args[1], value), true
}

// assign writes one field, from the text value of the expression given.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) assign(name string, key *Key, given ast.Expr, value string) string {
	found := r.writer.run.Info.Types[given].Type
	if found == nil {
		found = types.Typ[types.Invalid]
	}
	found = types.Default(found)
	// The argument of Insert is an `any`, so ask for the type of the value
	// that was given.
	if setting, ok := r.setting(given); ok {
		found = r.typeOf(setting.Type)
		if _, isInterface := found.Underlying().(*types.Interface); isInterface && setting.Value != nil {
			found = types.Default(r.writer.run.Info.Types[setting.Value].Type)
		}
	}
	if r.writer.typing {
		r.show(key, found)
	}
	basic, isBasic := found.(*types.Basic)
	switch {
	case key.Type == "float64" && (!isBasic || basic.Kind() != types.Float64):
		if isBasic && r.shifts(given) {
			value = basic.Name() + "(" + value + ")" // `1 << n` is an int in Insert, and not in float64()
		}
		value = "float64(" + value + ")"
	case key.Type == "any" && (!isBasic || basic.Kind() != types.Float64 && basic.Kind() != types.String && basic.Kind() != types.Bool):
		value = "cupNumber(" + value + ")"
	}
	return name + "." + key.Field + " = Some[" + key.Type + "](" + value + ")"
}

// shifts tells whether expr is computed at run time with a shift.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) shifts(expr ast.Expr) bool {
	found := false
	ast.Inspect(expr, func(child ast.Node) bool {
		if binary, ok := child.(*ast.BinaryExpr); ok && (binary.Op == token.SHL || binary.Op == token.SHR) {
			found = r.writer.run.Info.Types[expr].Value == nil
		}
		return !found
	})
	return found
}

// show records the type that the code shows for key.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) show(key *Key, found types.Type) {
	if key != nil {
		key.see(found)
	}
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
		r.show(r.key(call.Args[0]), r.typeOf(node.Type))
	}
}

// typeSwitch: a key that is switched on by type holds any value.
// cup: allow-plain part of LowerStepsFilter
func (r *rewriter) typeSwitch(node *ast.TypeSwitchStmt) {
	ast.Inspect(node.Assign, func(child ast.Node) bool {
		if assert, ok := child.(*ast.TypeAssertExpr); ok && r.writer.typing {
			if call, method := r.payloadCall(assert.X); method == "Get" {
				key := r.key(call.Args[0])
				if key != nil {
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
			if !r.writer.uses.imported(name.Name, path) {
				return r.refuse(node, "`%s` is the name of two packages in the module. Import `%s` with another name", name.Name, path)
			}
			if r.selected == nil {
				r.selected = map[*ast.Ident]bool{}
			}
			r.selected[node.Sel] = true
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
	if found == r.payload || r.copies[found] {
		return r.refuse(node, "the Payload given to other code is not in plain data. Use it only through %s", operations)
	}
	if found == r.receiver {
		return r.refuse(node, "the step uses itself in a way other than its settings. Put the code of the step in its method")
	}
	if !r.writer.ofPackage(found) {
		if from := found.Pkg(); from != nil && from != r.writer.run.Scope && found.Parent() == from.Scope() && !r.selected[node] {
			return r.refuse(node, "`%s` comes from `import . %q`. Import the package with a name", node.Name, from.Path())
		}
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
