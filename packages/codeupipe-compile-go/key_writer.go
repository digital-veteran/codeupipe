// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

// isSupport is for a key that asks for the type of an any field.
const isSupport = `// cupIs is true for a key that is there with a value of the type T.
func cupIs[T any](o Opt[any]) bool {
	_, is := o.Value.(T)
	return o.Set && is
}

`

// ask writes the question of a KeyPredicate. A field that has the type asks
// only if the key is there.
// cup: allow-plain part of LowerStepsFilter
func (w *stepWriter) ask(test *KeyTest) string {
	key := w.run.Keys.of(test.Name)
	wanted := keyFields[test.Type]
	if w.typing && wanted != "" {
		key.ask(wanted)
	}
	field := "payload." + key.Field
	switch {
	case wanted == "" || wanted == key.Type && wanted != "any":
		return field + ".Set"
	case wanted == "any":
		return "(" + field + ".Set && " + field + ".Value == nil)"
	}
	w.uses.Is = true
	return "cupIs[" + wanted + "](" + field + ")"
}
