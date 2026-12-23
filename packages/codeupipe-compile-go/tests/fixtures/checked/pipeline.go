// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

// Package checked has a step contract on each kind of step, on the pipeline
// and on the pipelines in it.
package checked

import (
	"context"
	"errors"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// LimitPredicate is true when the number of Key is not above Most.
type LimitPredicate struct {
	Key  string
	Most any
}

func (q LimitPredicate) Test(ctx context.Context, p *codeupipe.Payload) bool {
	value, _ := p.Get(q.Key).(float64)
	switch most := q.Most.(type) {
	case float64:
		return value <= most
	case int:
		return value <= float64(most)
	}
	return false
}

// ScaleFilter multiplies a number. Its conditions are about its settings.
type ScaleFilter struct {
	Key  string
	By   float64
	Most float64
}

func (f *ScaleFilter) Call(ctx context.Context, p *codeupipe.Payload) error {
	value, _ := p.Get(f.Key).(float64)
	p.Insert(f.Key, value*f.By)
	return nil
}

func (f *ScaleFilter) Requires() []codeupipe.Predicate {
	return []codeupipe.Predicate{
		codeupipe.KeyPredicate{Key: f.Key, Type: codeupipe.KeyNumber},
		LimitPredicate{f.Key, f.Most},
	}
}

func (f *ScaleFilter) Ensures() []codeupipe.Predicate {
	return []codeupipe.Predicate{LimitPredicate{Key: f.Key, Most: 2000}, &LimitPredicate{"price", 500}}
}

type ScalePipeline struct{}

func (ScalePipeline) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.AddFilter(&ScaleFilter{Key: "price", By: 2, Most: 1000})
	pipeline.AddFilter(&ScaleFilter{Key: "price", By: 3, Most: 1000})
	pipeline.AddFilter(&ScaleFilter{Key: "qty", By: 1.5, Most: 1000})
}

type LabelFilter struct{}

func (LabelFilter) Call(ctx context.Context, p *codeupipe.Payload) error {
	name, _ := p.Get("name").(string)
	p.Insert("label", "for "+name)
	return nil
}

func (LabelFilter) Requires() []codeupipe.Predicate {
	return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: "price"}}
}

func (LabelFilter) Ensures() []codeupipe.Predicate { return nil }

// ReadTap fails for a list with no price. It needs a list.
type ReadTap struct{}

func (ReadTap) Observe(ctx context.Context, p *codeupipe.Payload) error {
	if !p.Has("price") {
		return errors.New("no price")
	}
	return nil
}

func (ReadTap) Requires() []codeupipe.Predicate {
	return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: "items", Type: codeupipe.KeyList}}
}

type LabelPipeline struct{}

func (LabelPipeline) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.AddTap(ReadTap{})
	pipeline.AddPipeline(codeupipe.NewNamedPipeline(ScalePipeline{}))
	pipeline.AddValve(codeupipe.KeyPredicate{Key: "name", Type: codeupipe.KeyString}, LabelFilter{})
}

func (LabelPipeline) Requires() []codeupipe.Predicate {
	return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: "items"}}
}

func (LabelPipeline) Ensures() []codeupipe.Predicate {
	return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: "label", Type: codeupipe.KeyString}}
}

// PayFilter does not pay a price of 0, which its promise finds.
type PayFilter struct{}

func (PayFilter) Call(ctx context.Context, p *codeupipe.Payload) error {
	price, _ := p.Get("price").(float64)
	if price < 0 {
		return errors.New("a price below 0")
	}
	if price > 0 {
		p.Insert("paid", true)
	}
	return nil
}

func (PayFilter) Ensures() []codeupipe.Predicate {
	return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: "paid", Type: codeupipe.KeyBool}}
}

// CheckedPipeline is the outer pipeline. The keys "extra" and "none" are only
// in conditions, so they hold any value.
type CheckedPipeline struct{}

func (CheckedPipeline) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.AddTap(ReadTap{})
	pipeline.AddValve(codeupipe.KeyPredicate{Key: "none", Type: codeupipe.KeyNull}, PayFilter{})
	pipeline.AddPipeline(codeupipe.NewNamedPipeline(LabelPipeline{}))
}

func (CheckedPipeline) Requires() []codeupipe.Predicate {
	return []codeupipe.Predicate{
		codeupipe.KeyPredicate{Key: "extra", Type: codeupipe.KeyMap},
		LimitPredicate{Key: "price", Most: 5000.0},
	}
}

func (CheckedPipeline) Ensures() []codeupipe.Predicate {
	return []codeupipe.Predicate{LimitPredicate{Key: "qty", Most: 100}}
}
