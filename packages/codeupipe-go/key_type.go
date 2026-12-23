// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipe

// KeyType is a type of a Payload value, for a KeyPredicate.
type KeyType int

// The types of a Payload value. The zero KeyType is any of them.
const (
	KeyNull   KeyType = iota + 1 // nil
	KeyBool                      // bool
	KeyNumber                    // float64
	KeyString                    // string
	KeyList                      // []any
	KeyMap                       // map[string]any
)

// String gives the name that every runtime gives the type: "number".
// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
func (t KeyType) String() string {
	names := [...]string{"any", "null", "bool", "number", "string", "list", "map"}
	if t < 0 || int(t) >= len(names) {
		return "unknown"
	}
	return names[t]
}
