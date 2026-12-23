// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"

	codeupipecompile "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go"
)

// The modules of tests/expected are what the compiler writes for the
// fixtures. UPDATE_EXPECTED=1 writes them again.
func TestTheCompilerWritesTheExpectedModules(t *testing.T) {
	for fixture, pipeline := range map[string]string{"pricing": "PricingPipeline", "everything": "EverythingPipeline", "ledger": "LedgerPipeline", "checked": "CheckedPipeline"} {
		module, err := codeupipecompile.Compile([]string{"tests/fixtures/" + fixture}, pipeline, fixture)
		if err != nil {
			t.Fatal(err)
		}
		file := filepath.Join("tests/expected", fixture, fixture+".go")
		if os.Getenv("UPDATE_EXPECTED") == "1" {
			if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(file, []byte(module), 0o644); err != nil {
				t.Fatal(err)
			}
		}
		expected, err := os.ReadFile(file)
		if err != nil {
			t.Fatal(err)
		}
		if module != strings.ReplaceAll(string(expected), "\r\n", "\n") {
			t.Errorf("%s: the module differs from %s", fixture, file)
		}
	}
}

const head = `package refused

import (
	"context"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

type P struct{}
type S struct{ Key string }
`

func filter(body string) string {
	return "func (P) AddSteps(p *codeupipe.Pipeline) { p.AddFilter(S{Key: \"a\"}) }\n" +
		"func (s S) Call(ctx context.Context, payload *codeupipe.Payload) error {\n" + body + "\nreturn nil\n}\n"
}

func TestEachShapeThatIsNotPlainDataIsRefused(t *testing.T) {
	steps := func(body string) string {
		return "func (P) AddSteps(p *codeupipe.Pipeline) {\n" + body + "\n}\n" +
			"func (S) Call(context.Context, *codeupipe.Payload) error { return nil }\n"
	}
	contract := func(methods string) string {
		return steps("p.AddFilter(S{})") + "type Q struct{ Key string }\n" +
			"func (Q) Test(context.Context, *codeupipe.Payload) bool { return true }\n" + methods
	}
	requires := func(body string) string {
		return contract("func (s S) Requires() []codeupipe.Predicate {\n" + body + "\n}\n")
	}
	cases := map[string]struct{ source, message string }{
		"conditions that are made":   {requires("list := []codeupipe.Predicate{Q{}}\nreturn list"), "only gives its conditions"},
		"conditions from a call":     {requires("return shared()") + "func shared() []codeupipe.Predicate { return nil }\n", "only gives its conditions"},
		"a condition from a call":    {requires("return []codeupipe.Predicate{newQ()}") + "func newQ() Q { return Q{} }\n", "make each step as"},
		"a computed condition":       {requires("return []codeupipe.Predicate{Q{Key: s.Key + \"a\"}}"), "as a literal"},
		"a nil condition":            {requires("return []codeupipe.Predicate{nil}"), "make each step as"},
		"another result":             {contract("func (S) Requires() []codeupipe.KeyPredicate { return nil }\n"), "write it as `Requires() []codeupipe.Predicate`"},
		"a parameter":                {contract("func (S) Ensures(n int) []codeupipe.Predicate { return nil }\n"), "write it as `Ensures() []codeupipe.Predicate`"},
		"a pointer receiver":         {contract("func (*S) Ensures() []codeupipe.Predicate { return nil }\n"), "Add `&S{}`"},
		"a type that does not exist": {requires("return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: \"a\", Type: 9}}"), "has no type 9"},
		"an embedded contract": {steps("p.AddFilter(E{})") + "type base struct{}\nfunc (base) Requires() []codeupipe.Predicate { return nil }\n" +
			"type E struct{ base }\nfunc (E) Call(context.Context, *codeupipe.Payload) error { return nil }\n", "from a type that it embeds"},
		"an embedded type from elsewhere": {steps("p.AddFilter(E{})") + "type E struct{ elsewhere.Base }\nfunc (E) Call(context.Context, *codeupipe.Payload) error { return nil }\n",
			"not in the paths"},
		"a tap that promises": {"func (P) AddSteps(p *codeupipe.Pipeline) { p.AddTap(S{}) }\nfunc (S) Observe(context.Context, *codeupipe.Payload) error { return nil }\n" +
			"func (S) Ensures() []codeupipe.Predicate { return nil }\n", "a Tap has no Ensures"},
		"a condition that writes": {"func (P) AddSteps(p *codeupipe.Pipeline) {}\nfunc (P) Requires() []codeupipe.Predicate { return []codeupipe.Predicate{S{}} }\n" +
			"func (S) Test(_ context.Context, payload *codeupipe.Payload) bool {\npayload.Remove(\"a\")\nreturn true\n}\n", "only read the Payload"},
		"another method":         {filter("_ = payload.Lineage()"), "is not in plain data"},
		"a copy not kept":        {filter("_ = payload.Copy().ToDict()"), "is kept in a name"},
		"a merge from elsewhere": {filter("payload.Merge(other())") + "func other() *codeupipe.Payload { return nil }\n", "did not make"},
		"payload given":          {filter("keep(payload)") + "func keep(any) {}\n", "given to other code"},
		"a chain":                {filter("payload.Insert(\"a\", 1).Insert(\"b\", 2)"), "not in a chain"},
		"unknown key":            {filter("payload.Has(ctx.Err().Error())"), "not text in the code"},
		"a setting write":        {filter("s.Key = \"b\"\n_ = s"), "does not change its settings"},
		"the step itself":        {filter("_ = s"), "uses itself"},
		"a variable":             {filter("payload.Insert(\"a\", count)") + "var count = 1\n", "variable of the package"},
		"a tap that writes": {"func (P) AddSteps(p *codeupipe.Pipeline) { p.AddTap(S{}) }\n" +
			"func (S) Observe(_ context.Context, payload *codeupipe.Payload) error {\npayload.Remove(\"a\")\nreturn nil\n}\n",
			"only read the Payload"},
		"a loop in AddSteps":  {steps("for range 2 {\np.AddFilter(S{})\n}"), "AddSteps only adds steps"},
		"lineage":             {steps("p.Observe(false, true)"), "lineage is not compiled"},
		"a computed setting":  {steps("p.AddFilter(S{Key: name()})") + "func name() string { return \"a\" }\n", "as a literal"},
		"a constructor":       {steps("p.AddFilter(newS())") + "func newS() S { return S{} }\n", "make each step as"},
		"no source":           {steps("p.AddFilter(Missing{})"), "Give the file of each step"},
		"an embedded setting": {steps("p.AddFilter(E{S: S{}})") + "type E struct{ S }\nfunc (E) Call(context.Context, *codeupipe.Payload) error { return nil }\n", "embedded type"},
		"nested in itself":    {steps("p.AddPipeline(codeupipe.NewNamedPipeline(P{}))"), "nested in itself"},
	}
	for name, c := range cases {
		folder := t.TempDir()
		if err := os.WriteFile(filepath.Join(folder, "p.go"), []byte(head+c.source), 0o644); err != nil {
			t.Fatal(err)
		}
		_, err := codeupipecompile.Compile([]string{folder}, "P", "compiled")
		var refusal *codeupipecompile.Refusal
		if !errors.As(err, &refusal) || !strings.Contains(refusal.Message, c.message) {
			t.Errorf("%s: want a refusal with %q, got %v", name, c.message, err)
		}
	}
}
