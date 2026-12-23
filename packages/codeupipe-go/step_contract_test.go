// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipe_test

import (
	"context"
	"errors"
	"strings"
	"testing"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// Step contracts in Go: what the shared cases (conformance/cases/contract.json) do not show.

type BelowPredicate struct {
	Key   string
	Limit float64
}

func (q BelowPredicate) Test(_ context.Context, payload *codeupipe.Payload) bool {
	value, ok := payload.Get(q.Key).(float64)
	return ok && value < q.Limit
}

// CheckedFilter has conditions about its settings.
type CheckedFilter struct {
	Key  string
	Most float64
}

func (CheckedFilter) Call(_ context.Context, payload *codeupipe.Payload) error {
	payload.Insert("done", true)
	return nil
}

func (f CheckedFilter) Requires() []codeupipe.Predicate {
	return []codeupipe.Predicate{
		codeupipe.KeyPredicate{Key: f.Key, Type: codeupipe.KeyNumber},
		BelowPredicate{Key: f.Key, Limit: f.Most},
	}
}

func priced(price any) *codeupipe.Payload {
	return codeupipe.NewPayload(map[string]any{"price": price})
}

func wantError(t *testing.T, err error, want string) {
	t.Helper()
	if err == nil || err.Error() != want {
		t.Fatalf("error %v, want %q", err, want)
	}
}

func TestTheErrorHasTheStepTheSideAndTheConditionAndNotTheValue(t *testing.T) {
	ctx := context.Background()
	pipeline := codeupipe.NewPipeline()
	pipeline.AddFilter(CheckedFilter{"price", 10})
	pipeline.AddFilter(CheckedFilter{"price", 10})
	if _, err := pipeline.Run(ctx, priced(1)); err != nil {
		t.Fatal(err)
	}
	_, err := pipeline.Run(ctx, priced("secret"))
	wantError(t, err, "CheckedFilter requires KeyPredicate(price, number)")

	_, err = pipeline.Run(ctx, priced(9876))
	var broken *codeupipe.StepContractError
	if !errors.As(err, &broken) || *broken != (codeupipe.StepContractError{
		Step: "CheckedFilter", Side: "requires", Condition: "BelowPredicate"}) {
		t.Fatalf("error %#v", err)
	}
}

// LateFilter does not keep its promise when it has one.
type LateFilter struct{ Promises bool }

func (LateFilter) Call(context.Context, *codeupipe.Payload) error { return nil }

func (f LateFilter) Ensures() []codeupipe.Predicate {
	if !f.Promises {
		return nil
	}
	return []codeupipe.Predicate{&codeupipe.KeyPredicate{Key: "late"}}
}

func TestTheSecondStepOfATypeIsNamedWithItsNumber(t *testing.T) {
	pipeline := codeupipe.NewPipeline()
	pipeline.AddFilter(LateFilter{})
	pipeline.AddFilter(LateFilter{Promises: true})
	_, err := pipeline.Run(context.Background(), codeupipe.NewPayload(nil))
	wantError(t, err, "LateFilter#2 ensures KeyPredicate(late)")
	if got := pipeline.State().Executed(); len(got) != 1 {
		t.Fatalf("executed %v", got)
	}
}

type CheckedPipeline struct{}

func (CheckedPipeline) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.AddFilter(CheckedFilter{"price", 10})
}

func (CheckedPipeline) Requires() []codeupipe.Predicate {
	return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: "price"}}
}

func (CheckedPipeline) Ensures() []codeupipe.Predicate {
	return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: "total", Type: codeupipe.KeyNumber}}
}

func TestANamedPipelineIsNamedByItsTypeAlsoWhenItIsNestedTwice(t *testing.T) {
	ctx := context.Background()
	_, err := codeupipe.NewNamedPipeline(CheckedPipeline{}).Run(ctx, codeupipe.NewPayload(nil))
	wantError(t, err, "CheckedPipeline requires KeyPredicate(price)")

	outer := codeupipe.NewPipeline()
	outer.AddPipeline(codeupipe.NewNamedPipeline(CheckedPipeline{}))
	outer.AddPipeline(codeupipe.NewNamedPipeline(CheckedPipeline{}))
	_, err = outer.Run(ctx, priced(1))
	wantError(t, err, "CheckedPipeline ensures KeyPredicate(total, number)")
}

// AskedFilter counts how often it is asked for its conditions.
type AskedFilter struct{ asked *int }

func (AskedFilter) Call(context.Context, *codeupipe.Payload) error { return nil }

func (f AskedFilter) Requires() []codeupipe.Predicate {
	*f.asked++
	return nil
}

func TestTheConditionsAreReadOnceWhenTheStepIsAdded(t *testing.T) {
	asked := 0
	pipeline := codeupipe.NewPipeline()
	pipeline.AddFilter(AskedFilter{&asked})
	for range [3]int{} {
		if _, err := pipeline.Run(context.Background(), priced(1)); err != nil {
			t.Fatal(err)
		}
	}
	if asked != 1 {
		t.Fatalf("asked %d times", asked)
	}
}

func TestAValveCanAskAKeyPredicate(t *testing.T) {
	pipeline := codeupipe.NewPipeline()
	pipeline.AddValve(codeupipe.KeyPredicate{Key: "price", Type: codeupipe.KeyNumber}, CheckedFilter{"price", 10})
	if _, err := pipeline.Run(context.Background(), priced("text")); err != nil {
		t.Fatal(err)
	}
	if got := pipeline.State().Skipped(); len(got) != 1 {
		t.Fatalf("skipped %v", got)
	}
}

func TestAKeyPredicateWithATypeThatDoesNotExistIsFalse(t *testing.T) {
	odd := codeupipe.KeyPredicate{Key: "price", Type: 9}
	if odd.Test(context.Background(), priced(1)) || odd.String() != "KeyPredicate(price, unknown)" {
		t.Fatal(odd)
	}
}

type Paid struct{ Price float64 }

func (p *Paid) Copy() *Paid { copied := *p; return &copied }

type PaidPredicate struct{}

func (PaidPredicate) Test(_ context.Context, paid *Paid) bool { return paid.Price > 0 }

type ShipTap struct{}

func (ShipTap) Observe(context.Context, *Paid) error { return nil }

func (ShipTap) Requires() []codeupipe.PredicateOf[*Paid] {
	return []codeupipe.PredicateOf[*Paid]{PaidPredicate{}, PaidPredicate{}}
}

func TestATypeOfYourOwnHasConditionsOfYourOwn(t *testing.T) {
	pipeline := codeupipe.NewPipelineOf[*Paid]()
	pipeline.AddTap(ShipTap{})
	if _, err := pipeline.Run(context.Background(), &Paid{}); err != nil {
		t.Fatal(err)
	}
	wantError(t, pipeline.State().Errors()[0].Err, "ShipTap requires PaidPredicate")
}

type quiet struct{}

func (quiet) Call(context.Context, *codeupipe.Payload) error    { return nil }
func (quiet) Observe(context.Context, *codeupipe.Payload) error { return nil }

type ListFilter struct{ quiet }

func (ListFilter) Requires() []codeupipe.KeyPredicate { return nil }

type PointerFilter struct{ quiet }

func (*PointerFilter) Ensures() []codeupipe.Predicate { return nil }

type NilFilter struct{ quiet }

func (NilFilter) Requires() []codeupipe.Predicate { return []codeupipe.Predicate{nil} }

type PromiseTap struct{ quiet }

func (PromiseTap) Ensures() []codeupipe.Predicate { return nil }

type WrongPipeline struct{}

func (WrongPipeline) AddSteps(*codeupipe.Pipeline) {}
func (WrongPipeline) Requires(string) bool         { return true }

// Go says nothing about these, and a run would not check them.
func TestAStepContractThatARunWouldNotSeeIsRefused(t *testing.T) {
	refused := func(want string, add func(*codeupipe.Pipeline)) {
		t.Helper()
		defer func() {
			t.Helper()
			if said, _ := recover().(string); !strings.Contains(said, want) {
				t.Errorf("panic %q, want %q", said, want)
			}
		}()
		add(codeupipe.NewPipeline())
	}
	refused("ListFilter.Requires is not a step contract", func(p *codeupipe.Pipeline) { p.AddFilter(ListFilter{}) })
	refused("ListFilter.Requires is not a step contract", func(p *codeupipe.Pipeline) { p.AddFilter(&ListFilter{}) })
	refused("Add &PointerFilter{}", func(p *codeupipe.Pipeline) { p.AddValve(codeupipe.KeyPredicate{}, PointerFilter{}) })
	refused("gives a nil Predicate", func(p *codeupipe.Pipeline) { p.AddFilter(NilFilter{}) })
	refused("a Tap has no Ensures", func(p *codeupipe.Pipeline) { p.AddTap(PromiseTap{}) })
	refused("WrongPipeline.Requires is not", func(*codeupipe.Pipeline) { codeupipe.NewNamedPipeline(WrongPipeline{}) })
	codeupipe.NewPipeline().AddFilter(&PointerFilter{})
}
