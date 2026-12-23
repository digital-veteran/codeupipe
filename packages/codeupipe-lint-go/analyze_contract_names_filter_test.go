// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipelint

import (
	"strings"
	"testing"
)

const contractHead = `package demo

import (
	"context"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

`

const callMethod = "func (AFilter) Call(ctx context.Context, payload *codeupipe.Payload) error { return nil }\n"

// contractFindings gives the messages of CUP-I010 for one file with code.
func contractFindings(t *testing.T, code string) []string {
	t.Helper()
	var said []string
	for _, finding := range lintIn(t, map[string]string{"a_filter.go": contractHead + code}, LintOptions{}).findings {
		if finding.Rule == ContractNotChecked {
			said = append(said, finding.Message)
		}
	}
	return said
}

func TestAStepContractWithAWrongNameIsFound(t *testing.T) {
	for name, side := range map[string]string{
		"Require": "Requires", "requires": "Requires", "Requirements": "Requires", "Reqiures": "Requires",
		"Ensure": "Ensures", "ensures": "Ensures", "Ensurse": "Ensures",
	} {
		for _, result := range []string{"[]codeupipe.Predicate", "[]codeupipe.PredicateOf[*Order]", "[]codeupipe.KeyPredicate"} {
			said := contractFindings(t, "type AFilter struct{}\n\n"+callMethod+"func (AFilter) "+name+"() "+result+" { return nil }\n")
			want := "`" + name + "` is not read, so this step contract is never checked. The name is `" + side + "`."
			if len(said) != 1 || !strings.HasPrefix(said[0], want) {
				t.Errorf("%s() %s: %q", name, result, said)
			}
		}
	}
}

func TestAStepContractInAFieldIsFound(t *testing.T) {
	for _, name := range []string{"Requires", "ensures", "Require"} {
		said := contractFindings(t, "type AFilter struct{ "+name+" []codeupipe.Predicate }\n\n"+callMethod)
		if len(said) != 1 || !strings.HasPrefix(said[0], "`"+name+"` is a field") {
			t.Errorf("%s: %q", name, said)
		}
	}
}

func TestAStepContractOnAPredicateOrAHookIsFound(t *testing.T) {
	contract := "func (A) Requires() []codeupipe.Predicate { return nil }\n"
	said := contractFindings(t, "type A struct{}\n\nfunc (A) Test(ctx context.Context, payload *codeupipe.Payload) bool { return true }\n"+contract)
	if len(said) != 1 || !strings.HasPrefix(said[0], "A Predicate has no step contract") {
		t.Errorf("%q", said)
	}
	said = contractFindings(t, "type A struct{ codeupipe.HookBase }\n\n"+contract)
	if len(said) != 1 || !strings.HasPrefix(said[0], "A Hook has no step contract") {
		t.Errorf("%q", said)
	}
}

func TestARightStepContractAndASettingAreNotFound(t *testing.T) {
	for _, code := range []string{
		"func (AFilter) Requires() []codeupipe.Predicate { return nil }\n",
		"func (AFilter) Ensures() []codeupipe.PredicateOf[*Order] { return nil }\n",
		"func (AFilter) RequiredKeys() []string { return nil }\n",
		"func (AFilter) Require() error { return nil }\n",
		"func (AFilter) Conditions() []codeupipe.Predicate { return nil }\n",
		"func requirePrice() []codeupipe.Predicate { return nil }\n",
		"type Needs struct{ Required []string }\n",
	} {
		if said := contractFindings(t, "type AFilter struct{}\n\n"+callMethod+code); len(said) != 0 {
			t.Errorf("%s: %q", code, said)
		}
	}
}

func TestAnUncheckedContractFailsTheRunAndACommentAllowsIt(t *testing.T) {
	file := func(comment string) map[string]string {
		return map[string]string{"a_filter.go": contractHead + "type AFilter struct{}\n\n" + callMethod + comment +
			"func (AFilter) Require() []codeupipe.Predicate { return nil }\n"}
	}
	got := lintIn(t, file(""), LintOptions{})
	sameFound(t, got, "a_filter.go:12 CUP-I010")
	if got.exitCode != 1 {
		t.Fatalf("exit code %d, want 1", got.exitCode)
	}
	got = lintIn(t, file("\n// cup: allow-unchecked-contract another tool reads it\n"), LintOptions{})
	sameFound(t, got)
	if got.suppressed != 1 {
		t.Fatalf("suppressed %d, want 1", got.suppressed)
	}
}
