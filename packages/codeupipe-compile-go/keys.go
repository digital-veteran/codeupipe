// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import "go/types"

// Key is one key that the steps use, and the field that holds it.
type Key struct {
	Name  string
	Field string
	Type  string // "float64", "bool", "string" or "any"; "" while no step shows one
	asked string // the type that the KeyPredicates of the valves ask for
}

// Keys is the keys of the module, in the order in which the steps use them.
type Keys struct {
	byName map[string]*Key
	fields map[string]int
	All    []*Key
}

// cup: allow-plain the table that TypeKeysFilter fills
func (k *Keys) of(name string) *Key {
	if key, found := k.byName[name]; found {
		return key
	}
	if k.byName == nil {
		// The struct has methods and a field with these names.
		k.byName, k.fields = map[string]*Key{}, map[string]int{"ToDict": 1, "Copy": 1, "Merge": 1, "CupOther": 1}
	}
	field := exported(name)
	k.fields[field]++
	if count := k.fields[field]; count > 1 {
		field += "_" + twoDigits(count)
	}
	key := &Key{Name: name, Field: field}
	k.byName[name] = key
	k.All = append(k.All, key)
	return key
}

// see records that the code shows the key with the type found. A key that
// two places show with two types holds any value.
// cup: allow-plain the table that TypeKeysFilter fills
func (k *Key) see(found types.Type) {
	seen := plainType(found)
	switch k.Type {
	case "", seen:
		k.Type = seen
	default:
		k.Type = "any"
	}
}

// ask records that a KeyPredicate asks for the type found. A KeyPredicate does
// not give a key its type, because the value can be of another one.
// cup: allow-plain the table that TypeKeysFilter fills
func (k *Key) ask(found string) {
	if k.asked == "" || k.asked == found {
		k.asked = found
	} else {
		k.asked = "any"
	}
}

// settle gives the key its type, when the steps and the KeyPredicates are read.
// cup: allow-plain the table that TypeKeysFilter fills
func (k *Key) settle() {
	if k.Type == "" || k.asked != "" && k.asked != k.Type {
		k.Type = "any"
	}
}

// plainType gives the field type for a value of the type found. An integer
// is a number, as in the Payload. A named type stays itself in a Payload, so
// it is any.
// cup: allow-plain a question about a type
func plainType(found types.Type) string {
	basic, ok := found.(*types.Basic)
	if !ok {
		return "any"
	}
	switch {
	case basic.Info()&(types.IsInteger|types.IsFloat) != 0:
		return "float64"
	case basic.Info()&types.IsBoolean != 0:
		return "bool"
	case basic.Info()&types.IsString != 0:
		return "string"
	}
	return "any"
}
