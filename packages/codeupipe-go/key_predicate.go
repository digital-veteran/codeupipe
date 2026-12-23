// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipe

import "context"

// KeyPredicate is true when the Payload has Key and its value has the type
// Type. With no Type the key is only there, also with a nil value.
//
//	codeupipe.KeyPredicate{Key: "price", Type: codeupipe.KeyNumber}
//
// It is the one Predicate that the library has. A tool can read which key it
// is about, which it cannot do for a Predicate of your own.
type KeyPredicate struct {
	Key  string
	Type KeyType
}

// Test is true when the key is there and has the type.
func (q KeyPredicate) Test(_ context.Context, payload *Payload) bool {
	if q.Type == 0 {
		return payload.Has(q.Key)
	}
	var is bool
	switch value := payload.Get(q.Key); q.Type {
	case KeyNull:
		is = value == nil && payload.Has(q.Key)
	case KeyBool:
		_, is = value.(bool)
	case KeyNumber:
		_, is = value.(float64)
	case KeyString:
		_, is = value.(string)
	case KeyList:
		_, is = value.([]any)
	case KeyMap:
		_, is = value.(map[string]any)
	}
	return is
}

// String gives "KeyPredicate(price, number)", as an error names it.
func (q KeyPredicate) String() string {
	if q.Type == 0 {
		return "KeyPredicate(" + q.Key + ")"
	}
	return "KeyPredicate(" + q.Key + ", " + q.Type.String() + ")"
}
