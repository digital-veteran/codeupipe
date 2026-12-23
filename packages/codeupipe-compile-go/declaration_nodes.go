// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/types"
	"sort"
)

// of gives the nodes that declare found: a function, a block of constants,
// or a type with its methods.
// cup: allow-plain a question to the index
func (d *Declarations) of(found types.Object) []ast.Node {
	switch found.(type) {
	case *types.Func:
		if decl := d.Funcs[found]; decl != nil {
			return []ast.Node{decl}
		}
	case *types.Const:
		if decl := d.Consts[found]; decl != nil {
			return []ast.Node{decl}
		}
	case *types.TypeName:
		spec := d.Types[found.Name()]
		if spec == nil {
			return nil
		}
		nodes := []ast.Node{spec}
		var names []string
		for name := range d.Methods[found.Name()] {
			names = append(names, name)
		}
		sort.Strings(names)
		for _, name := range names {
			nodes = append(nodes, d.Methods[found.Name()][name])
		}
		return nodes
	}
	return nil
}
