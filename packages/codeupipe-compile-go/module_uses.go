// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipecompile

import "go/types"

// ModuleUses is what the steps use from outside their methods: imports,
// declarations of their package, and settings that are lists or maps.
type ModuleUses struct {
	Imports map[string]string // name to path
	Objects []types.Object    // of the package, in the order first used
	seen    map[types.Object]bool
	Vars    []string // the settings that the module keeps in variables
	vars    map[string]bool

	Snapshot bool // a step takes the Payload as a map: ToDict
	Copies   bool // a step takes a copy of the Payload
	Merges   bool // a step merges a copy into a Payload
	Is       bool // a KeyPredicate asks for the type of an any field
}

// cup: allow-plain the list that LowerStepsFilter fills
func (u *ModuleUses) object(found types.Object) {
	if u.seen == nil {
		u.seen = map[types.Object]bool{}
	}
	if !u.seen[found] {
		u.seen[found] = true
		u.Objects = append(u.Objects, found)
	}
}

// cup: allow-plain the list that LowerStepsFilter fills
func (u *ModuleUses) variable(name, declaration string) {
	if u.vars == nil {
		u.vars = map[string]bool{}
	}
	if !u.vars[name] {
		u.vars[name] = true
		u.Vars = append(u.Vars, declaration)
	}
}

// imported keeps an import of a step. It is false when the name already is
// another package: a file of the step has it, or the module itself.
// cup: allow-plain the list that LowerStepsFilter fills
func (u *ModuleUses) imported(name, path string) bool {
	if other, found := u.Imports[name]; found && other != path {
		return false
	}
	u.Imports[name] = path
	return true
}

// newModuleUses has the imports of the module itself.
func newModuleUses() *ModuleUses {
	return &ModuleUses{Imports: map[string]string{"context": "context", "time": "time"}}
}
