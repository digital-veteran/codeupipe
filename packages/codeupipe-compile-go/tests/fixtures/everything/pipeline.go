// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

// Package everything uses each shape that the compiler takes.
package everything

import (
	"context"
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

const greeting = "Welcome"

// Tier is a type of the package.
type Tier struct{ Name string }

func (t Tier) Upper() string { return strings.ToUpper(t.Name) }

func round(value float64) float64 { return math.Round(value*100) / 100 }

type CleanFilter struct{}

func (CleanFilter) Call(ctx context.Context, p *codeupipe.Payload) error {
	email, ok := p.Get("email").(string)
	if !ok {
		return errors.New("no email")
	}
	p.Insert("email", strings.ToLower(strings.TrimSpace(email)))
	return nil
}

type GreetFilter struct{}

func (GreetFilter) Call(_ context.Context, p *codeupipe.Payload) error {
	p.Insert("greeting", fmt.Sprintf("%s, %v (%s)", greeting, p.Get("email"), Tier{"gold"}.Upper()))
	p.Insert("length", len(greeting))
	return nil
}

type AppendFilter struct {
	Key   string
	Value any
}

func (f AppendFilter) Call(ctx context.Context, p *codeupipe.Payload) error {
	var list []any
	switch items := p.Get(f.Key).(type) {
	case nil:
	case []any:
		list = append(list, items...)
	default:
		return fmt.Errorf("'%s' is not a list: %v", f.Key, items)
	}
	p.Insert(f.Key, append(list, f.Value))
	return nil
}

type CopyFilter struct{ From, To string }

func (f CopyFilter) Call(ctx context.Context, p *codeupipe.Payload) error {
	p.Insert(f.To, p.Get(f.From))
	if p.Has(f.From) {
		p.Remove(f.From)
	}
	return nil
}

// RatioFilter divides by a setting that is zero, which builds only when the
// setting is not a constant. It also names its result.
type RatioFilter struct{ Over float64 }

func (f RatioFilter) Call(ctx context.Context, p *codeupipe.Payload) (err error) {
	total, _ := p.Get("total").(float64)
	p.Insert("ratio", total > 1/f.Over)
	return
}

type TotalFilter struct {
	Rates []float64
	Count int
}

func (f *TotalFilter) Call(ctx context.Context, p *codeupipe.Payload) error {
	total, _ := p.Get("total").(float64)
	for _, rate := range f.Rates {
		total += rate * float64(f.Count)
	}
	p.Insert("total", round(total))
	return nil
}

type HasEmailPredicate struct{}

func (HasEmailPredicate) Test(ctx context.Context, p *codeupipe.Payload) bool {
	return p.Has("email")
}

type CountTap struct{}

func (CountTap) Observe(ctx context.Context, p *codeupipe.Payload) error {
	if p.Get("total") == nil {
		return errors.New("no total")
	}
	return nil
}

type Inner struct{}

func (Inner) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.AddTap(CountTap{})
	pipeline.AddFilter(&TotalFilter{Rates: []float64{0.5, 1.25}, Count: 2})
	pipeline.AddFilter(&TotalFilter{[]float64{1}, 1})
	pipeline.AddFilter(RatioFilter{})
}

type TraceHook struct{ codeupipe.HookBase }

type EverythingPipeline struct{}

func (EverythingPipeline) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.UseHook(TraceHook{})
	clean := CleanFilter{}
	pipeline.AddValve(HasEmailPredicate{}, clean)
	pipeline.AddValve(HasEmailPredicate{}, GreetFilter{})
	pipeline.AddFilter(AppendFilter{Key: "tags", Value: "new"})
	pipeline.AddFilter(AppendFilter{Key: "tags", Value: 7})
	pipeline.AddFilter(CopyFilter{From: "note", To: "kept"})
	pipeline.AddPipeline(codeupipe.NewNamedPipeline(Inner{}))
	pipeline.AddTap(CountTap{})
}
