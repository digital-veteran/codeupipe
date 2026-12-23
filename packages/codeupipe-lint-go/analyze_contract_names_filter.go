// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipelint

import (
	"context"
	"fmt"
	"go/ast"
	"strings"
)

// AnalyzeContractNamesFilter finds a step contract that no run checks: CUP-I010.
//
// The Pipeline reads the methods Requires and Ensures of a step. A step with
// Require builds and runs, with no check and no message. Flagged:
//
//   - a method with a name that is nearly Requires or Ensures (Require,
//     requires, Ensurse), when its result is a list of Predicates;
//   - a field with such a name, or with the name itself, when its type is a
//     list of Predicates: the Pipeline reads a method;
//   - Requires or Ensures on a Predicate or a Hook, which have none.
//
// A method such as RequiredKeys() []string is not flagged: its result has no
// Predicate.
//
// Reads Sources. Writes Findings.
type AnalyzeContractNamesFilter struct{}

func (f AnalyzeContractNamesFilter) Call(ctx context.Context, run *LintRun) error {
	for _, source := range run.Sources {
		kinds := map[string]PrimitiveKind{}
		for _, primitive := range PrimitivesIn(source.File) {
			kinds[primitive.Name] = primitive.Kind
		}
		found := func(name *ast.Ident, what string) {
			if what != "" {
				run.Findings = append(run.Findings, MakeFinding(source, name.Pos(), ContractNotChecked, what, 0))
			}
		}
		for _, declaration := range source.File.Decls {
			if method, ok := declaration.(*ast.FuncDecl); ok && method.Recv != nil {
				results := method.Type.Results
				if countFields(results) == 1 && f.isPredicates(results.List[0].Type) {
					kind, known := kinds[ReceiverName(method)]
					found(method.Name, f.method(method.Name.Name, kind, known))
				}
			}
		}
		ast.Inspect(source.File, func(node ast.Node) bool {
			if fields, ok := node.(*ast.StructType); ok {
				for _, field := range fields.Fields.List {
					for _, name := range field.Names {
						if side := f.side(name.Name); side != "" && f.isPredicates(field.Type) {
							found(name, fmt.Sprintf("`%s` is a field, so this step contract is never checked. "+
								"Write a method, `%s() []codeupipe.Predicate`", name.Name, side))
						}
					}
				}
			}
			return true
		})
	}
	return nil
}

// method says what is wrong with a method that gives Predicates, or "".
func (f AnalyzeContractNamesFilter) method(name string, kind PrimitiveKind, known bool) string {
	side := f.side(name)
	switch {
	case side == "":
		return ""
	case side != name:
		return fmt.Sprintf("`%s` is not read, so this step contract is never checked. The name is `%s`", name, side)
	case known && (kind == PredicateKind || kind == HookKind):
		return fmt.Sprintf("A %s has no step contract, so `%s` is never checked", kind.Name(), name)
	}
	return ""
}

// isPredicates is true for a list of Predicates: []codeupipe.Predicate,
// []codeupipe.PredicateOf[P], and a list of one type of Predicate.
func (AnalyzeContractNamesFilter) isPredicates(expr ast.Expr) bool {
	list, ok := expr.(*ast.ArrayType)
	if !ok {
		return false
	}
	name := typeName(list.Elt)
	return strings.HasSuffix(name, "Predicate") || name == "PredicateOf"
}

// side gives the side that name is or nearly is: Requires for Require,
// requires and Requirements.
func (f AnalyzeContractNamesFilter) side(name string) string {
	plain := strings.ToLower(strings.Trim(name, "_"))
	for _, side := range []string{"Requires", "Ensures"} {
		lower := strings.ToLower(side)
		if strings.HasPrefix(plain, lower[:len(lower)-2]) || f.distance(plain, lower) <= 2 {
			return side
		}
	}
	return ""
}

// distance is the number of letters to add, remove or change to make a into b.
func (AnalyzeContractNamesFilter) distance(a, b string) int {
	row := make([]int, len(b)+1)
	for j := range row {
		row[j] = j
	}
	for i := 0; i < len(a); i++ {
		before := row[0]
		row[0] = i + 1
		for j := 0; j < len(b); j++ {
			change := before
			if a[i] != b[j] {
				change++
			}
			before = row[j+1]
			row[j+1] = min(row[j]+1, row[j+1]+1, change)
		}
	}
	return row[len(b)]
}
