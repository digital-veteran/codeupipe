// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile

import (
	"context"
	"go/ast"
	"go/importer"
	"go/parser"
	"go/types"
)

const runtimePath = "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"

// runtimeStub is the part of the runtime that the steps of a pipeline use,
// for the type check. With it, the compiler does not need the module of the
// project to find the runtime.
const runtimeStub = `package codeupipe

import "context"

type Payload struct{}

func (*Payload) Get(string) any
func (*Payload) Has(string) bool
func (*Payload) Insert(string, any) *Payload
func (*Payload) Remove(string) *Payload
func (*Payload) Merge(*Payload) *Payload
func (*Payload) Copy() *Payload
func (*Payload) ToDict() map[string]any
func (*Payload) WithTrace(string) *Payload
func (*Payload) TraceID() string
func (*Payload) Lineage() []string
func (*Payload) Stamp(string)
func NewPayload(map[string]any) *Payload

type KeyType int

const (
	KeyNull KeyType = iota + 1
	KeyBool
	KeyNumber
	KeyString
	KeyList
	KeyMap
)

type KeyPredicate struct {
	Key  string
	Type KeyType
}

func (KeyPredicate) Test(context.Context, *Payload) bool

type Filter interface{ Call(context.Context, *Payload) error }
type Predicate interface{ Test(context.Context, *Payload) bool }
type Tap interface{ Observe(context.Context, *Payload) error }
type Hook interface{}
type HookBase struct{}
type NamedPipeline interface{ AddSteps(*Pipeline) }
type Pipeline struct{}

func NewPipeline() *Pipeline
func NewNamedPipeline(NamedPipeline) *Pipeline
func (*Pipeline) AddFilter(Filter)
func (*Pipeline) AddValve(Predicate, Filter)
func (*Pipeline) AddTap(Tap)
func (*Pipeline) AddPipeline(*Pipeline)
func (*Pipeline) UseHook(Hook)
func (*Pipeline) Observe(bool, bool)
`

// CheckTypesFilter finds the type of each expression, with go/types. An
// import that cannot be found (a package of the project) is not an error
// here: what comes from it has no known type, so a key that it writes holds
// any value.
//
// Reads Fset and Files. Writes Info, Scope and Decls.
type CheckTypesFilter struct{}

func (CheckTypesFilter) Call(ctx context.Context, run *CompileRun) error {
	stub, err := parser.ParseFile(run.Fset, "codeupipe_stub.go", runtimeStub, 0)
	if err != nil {
		return err
	}
	standard := importer.Default()
	runtime, err := (&types.Config{Importer: standard}).Check(runtimePath, run.Fset, []*ast.File{stub}, nil)
	if err != nil {
		return err
	}
	run.Info = &types.Info{
		Types: map[ast.Expr]types.TypeAndValue{},
		Defs:  map[*ast.Ident]types.Object{},
		Uses:  map[*ast.Ident]types.Object{},
	}
	config := types.Config{
		Importer: withRuntime{runtime: runtime, standard: standard},
		Error:    func(error) {}, // go on, and type what can be typed
	}
	run.Scope, _ = config.Check(run.Files[0].Name.Name, run.Fset, run.Files, run.Info)
	run.Decls = declarationsOf(run.Files, run.Info)
	return nil
}
