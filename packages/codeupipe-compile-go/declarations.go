// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"go/ast"
	"go/types"
)

// Declarations finds the declaration of each name of the package.
type Declarations struct {
	Types   map[string]*ast.TypeSpec
	Methods map[string]map[string]*ast.FuncDecl // by type, then by name
	Funcs   map[types.Object]*ast.FuncDecl
	Consts  map[types.Object]*ast.GenDecl
}

// cup: allow-plain the index that CheckTypesFilter makes
func declarationsOf(files []*ast.File, info *types.Info) *Declarations {
	found := &Declarations{
		Types:   map[string]*ast.TypeSpec{},
		Methods: map[string]map[string]*ast.FuncDecl{},
		Funcs:   map[types.Object]*ast.FuncDecl{},
		Consts:  map[types.Object]*ast.GenDecl{},
	}
	for _, file := range files {
		for _, decl := range file.Decls {
			found.add(decl, info)
		}
	}
	return found
}

// cup: allow-plain the index that CheckTypesFilter makes
func (d *Declarations) add(decl ast.Decl, info *types.Info) {
	switch decl := decl.(type) {
	case *ast.FuncDecl:
		if decl.Recv == nil {
			d.Funcs[info.Defs[decl.Name]] = decl
			return
		}
		name := receiverType(decl)
		if d.Methods[name] == nil {
			d.Methods[name] = map[string]*ast.FuncDecl{}
		}
		d.Methods[name][decl.Name.Name] = decl
	case *ast.GenDecl:
		for _, spec := range decl.Specs {
			switch spec := spec.(type) {
			case *ast.TypeSpec:
				d.Types[spec.Name.Name] = spec
			case *ast.ValueSpec:
				for _, name := range spec.Names {
					if _, constant := info.Defs[name].(*types.Const); constant {
						d.Consts[info.Defs[name]] = decl
					}
				}
			}
		}
	}
}

// receiverType gives the name of the type that a method is of.
// cup: allow-plain a question about a declaration
func receiverType(method *ast.FuncDecl) string {
	expr := method.Recv.List[0].Type
	if star, ok := expr.(*ast.StarExpr); ok {
		expr = star.X
	}
	if index, ok := expr.(*ast.IndexExpr); ok {
		expr = index.X
	}
	if name, ok := expr.(*ast.Ident); ok {
		return name.Name
	}
	return ""
}
