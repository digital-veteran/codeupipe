// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe_test

import (
	"context"
	"testing"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// KeyPredicate: what the shared cases (conformance/cases/key_predicate.json) do not show.

func TestKeyPredicatePrintsAsItsQuestion(t *testing.T) {
	same(t, codeupipe.KeyPredicate{Key: "price", Type: codeupipe.KeyNumber}.String(), "KeyPredicate(price, number)")
	same(t, codeupipe.KeyPredicate{Key: "price"}.String(), "KeyPredicate(price)")
}

func TestAnIntIsANumberForAKeyPredicate(t *testing.T) {
	payload := codeupipe.NewPayload(map[string]any{"price": 1})
	payload.Insert("qty", 2)
	for _, key := range []string{"price", "qty"} {
		if !(codeupipe.KeyPredicate{Key: key, Type: codeupipe.KeyNumber}).Test(context.Background(), payload) {
			t.Errorf("%s is not a number", key)
		}
	}
}
