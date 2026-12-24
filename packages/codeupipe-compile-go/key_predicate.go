// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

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
