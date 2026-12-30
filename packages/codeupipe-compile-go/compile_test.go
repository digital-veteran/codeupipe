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
	for fixture, pipeline := range map[string]string{"pricing": "PricingPipeline", "everything": "EverythingPipeline", "ledger": "LedgerPipeline", "edges": "EdgesPipeline"} {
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
	cases := map[string]struct{ source, message string }{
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
		"a loop in AddSteps":         {steps("for range 2 {\np.AddFilter(S{})\n}"), "AddSteps only adds steps"},
		"lineage":                    {steps("p.Observe(false, true)"), "lineage is not compiled"},
		"a computed setting":         {steps("p.AddFilter(S{Key: name()})") + "func name() string { return \"a\" }\n", "as a literal"},
		"a constructor":              {steps("p.AddFilter(newS())") + "func newS() S { return S{} }\n", "make each step as"},
		"no source":                  {steps("p.AddFilter(Missing{})"), "Give the file of each step"},
		"an embedded setting":        {steps("p.AddFilter(E{S: S{}})") + "type E struct{ S }\nfunc (E) Call(context.Context, *codeupipe.Payload) error { return nil }\n", "embedded type"},
		"a dot import":               {filter("payload.Insert(\"a\", ToUpper(\"b\"))"), "Import the package with a name"},
		"two packages with one name": {filter("payload.Insert(\"a\", time.ToUpper(\"b\"))"), "the name of two packages"},
		"nested in itself":           {steps("p.AddPipeline(codeupipe.NewNamedPipeline(P{}))"), "nested in itself"},
	}
	imports := map[string]string{"a dot import": `. "strings"`, "two packages with one name": `time "strings"`}
	for name, c := range cases {
		folder := t.TempDir()
		source := strings.Replace(head, "import (", "import (\n"+imports[name], 1) + c.source
		if err := os.WriteFile(filepath.Join(folder, "p.go"), []byte(source), 0o644); err != nil {
			t.Fatal(err)
		}
		_, err := codeupipecompile.Compile([]string{folder}, "P", "compiled")
		var refusal *codeupipecompile.Refusal
		if !errors.As(err, &refusal) || !strings.Contains(refusal.Message, c.message) {
			t.Errorf("%s: want a refusal with %q, got %v", name, c.message, err)
		}
	}
}
