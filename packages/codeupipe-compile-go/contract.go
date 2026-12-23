// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

// Contract is the step contract of a step or of a pipeline: the conditions
// of each side, in order. It is nil when there is none.
type Contract struct {
	Requires []*StepUnit
	Ensures  []*StepUnit
}

// KeyTest is a codeupipe.KeyPredicate: the key, and the type that its value
// must have, or "" for any.
type KeyTest struct {
	Name string
	Type string
}

// keyTypes are the names of the types of codeupipe.KeyType, in its order.
var keyTypes = []string{"", "null", "bool", "number", "string", "list", "map"}

// keyFields are the Go types of the values that a KeyTest asks for.
var keyFields = map[string]string{"null": "any", "bool": "bool", "number": "float64", "string": "string",
	"list": "[]any", "map": "map[string]any"}

// title gives the name of a KeyPredicate in an error.
// cup: allow-plain a name for a condition of the module
func (k KeyTest) title() string {
	if k.Type == "" {
		return "KeyPredicate(" + k.Name + ")"
	}
	return "KeyPredicate(" + k.Name + ", " + k.Type + ")"
}
