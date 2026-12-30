// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipecompile_test

import (
	"context"
	"reflect"
	"testing"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/expected/edges"
	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/expected/everything"
	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/expected/ledger"
	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/expected/pricing"
	fixtureedges "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/fixtures/edges"
	fixtureeverything "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/fixtures/everything"
	fixtureledger "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/fixtures/ledger"
	fixturepricing "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/fixtures/pricing"
	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// plain gives the struct of a module as the map of a Payload, and set fills
// the struct from such a map. The key of each field is given by keys.
func plain(data any, keys map[string]string) map[string]any {
	out := map[string]any{}
	value := reflect.ValueOf(data)
	for field, key := range keys {
		opt := value.FieldByName(field)
		if opt.FieldByName("Set").Bool() {
			out[key] = opt.FieldByName("Value").Interface()
		}
	}
	return out
}

func set(data any, keys map[string]string, input map[string]any) {
	value := reflect.ValueOf(data).Elem()
	for field, key := range keys {
		if given, found := input[key]; found {
			opt := value.FieldByName(field)
			if given != nil {
				opt.FieldByName("Value").Set(reflect.ValueOf(given))
			}
			opt.FieldByName("Set").SetBool(true)
		}
	}
}

type events []string

func (e *events) add(kind, step string) { *e = append(*e, kind+":"+step) }

type liveHook struct{ events *events }

func (h liveHook) Before(_ context.Context, step string, _ *codeupipe.Payload) {
	h.events.add("before", step)
}
func (h liveHook) After(_ context.Context, step string, _ *codeupipe.Payload) {
	h.events.add("after", step)
}
func (h liveHook) OnError(_ context.Context, step string, _ error, _ *codeupipe.Payload) {
	h.events.add("error", step)
}

type plainHook struct{ events *events }

func (h plainHook) Before(_ context.Context, step string, _ *everything.EverythingData) {
	h.events.add("before", step)
}
func (h plainHook) After(_ context.Context, step string, _ *everything.EverythingData) {
	h.events.add("after", step)
}
func (h plainHook) OnError(_ context.Context, step string, _ error, _ *everything.EverythingData) {
	h.events.add("error", step)
}

func message(err error) string {
	if err == nil {
		return ""
	}
	return err.Error()
}

func TestCompiledPricingGivesTheOutputOfThePipeline(t *testing.T) {
	keys := map[string]string{"Price": "price", "Qty": "qty", "Bulk": "bulk"}
	for _, input := range []map[string]any{
		{}, {"price": 100.0, "qty": 12.0}, {"price": 99.99, "qty": 2.0}, {"price": 0.0}, {"qty": 10.0, "bulk": false},
	} {
		pipeline := codeupipe.NewNamedPipeline(fixturepricing.PricingPipeline{})
		live, liveErr := pipeline.Run(context.Background(), codeupipe.NewPayload(input))
		var data pricing.PricingData
		set(&data, keys, input)
		before := data
		var state pricing.State
		watched, watchedErr := pricing.RunObserved(context.Background(), data, &state)
		direct, directErr := pricing.Run(context.Background(), data)
		if message(liveErr) != message(watchedErr) || message(liveErr) != message(directErr) || data != before {
			t.Fatalf("%v: %v, %v, %v", input, liveErr, watchedErr, directErr)
		}
		if !reflect.DeepEqual(live.ToDict(), plain(watched, keys)) || watched != direct {
			t.Errorf("%v: live %v, compiled %v", input, live.ToDict(), plain(watched, keys))
		}
		liveState := pipeline.State()
		if !reflect.DeepEqual(liveState.Executed(), state.Executed) || len(liveState.Errors()) != len(state.Errors) {
			t.Errorf("%v: state %v and %v", input, liveState.Executed(), state.Executed)
		}
	}
}

func TestCompiledEverythingGivesTheOutputOfThePipeline(t *testing.T) {
	keys := map[string]string{"Email": "email", "Greeting": "greeting", "Length": "length", "Tags": "tags",
		"Kept": "kept", "Note": "note", "Total": "total", "Ratio": "ratio"}
	for _, input := range []map[string]any{
		{}, {"email": "  A@B.C ", "note": "x", "total": 1.0}, {"email": "a", "tags": []any{"old"}, "note": nil},
		{"tags": "not a list"}, {"note": map[string]any{"deep": []any{1.0, true, nil}}, "kept": "gone"},
	} {
		var liveEvents, plainEvents events
		pipeline := codeupipe.NewNamedPipeline(fixtureeverything.EverythingPipeline{})
		pipeline.UseHook(liveHook{&liveEvents})
		live, liveErr := pipeline.Run(context.Background(), codeupipe.NewPayload(input))
		var data everything.EverythingData
		set(&data, keys, input)
		var state everything.State
		out, err := everything.RunObserved(context.Background(), data, &state, plainHook{&plainEvents})
		if message(liveErr) != message(err) || !reflect.DeepEqual(liveEvents, plainEvents) {
			t.Fatalf("%v: %v %v, %v %v", input, liveErr, err, liveEvents, plainEvents)
		}
		if liveErr == nil && !reflect.DeepEqual(live.ToDict(), plain(out, keys)) {
			t.Errorf("%v: live %v, compiled %v", input, live.ToDict(), plain(out, keys))
		}
		liveState := pipeline.State()
		if !reflect.DeepEqual(liveState.Executed(), append([]string{}, state.Executed...)) ||
			!reflect.DeepEqual(liveState.Skipped(), append([]string{}, state.Skipped...)) ||
			len(liveState.Errors()) != len(state.Errors) {
			t.Errorf("%v: state %v %v, %v %v", input, liveState.Executed(), liveState.Skipped(), state.Executed, state.Skipped)
		}
	}
}

func TestTimingsAreKeptOnlyWhenAsked(t *testing.T) {
	var state pricing.State
	if _, err := pricing.RunObserved(context.Background(), pricing.PricingData{}, &state); err != nil || state.Timings != nil {
		t.Fatal("timings with timing off", err)
	}
	state.Timing = true
	if _, err := pricing.RunObserved(context.Background(), pricing.PricingData{}, &state); err != nil {
		t.Fatal(err)
	}
	// A Tap is not timed, as in the pipeline.
	if _, timed := state.Timings["DiscountFilter"]; !timed || len(state.Timings) != 2 {
		t.Fatalf("timings %v", state.Timings)
	}
}

func BenchmarkPricingPipeline(b *testing.B) {
	pipeline := codeupipe.NewNamedPipeline(fixturepricing.PricingPipeline{})
	input := codeupipe.NewPayload(map[string]any{"price": 100, "qty": 12})
	for i := 0; i < b.N; i++ {
		if _, err := pipeline.Run(context.Background(), input); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkPricingCompiled(b *testing.B) {
	input := pricing.PricingData{Price: pricing.Some(100.0), Qty: pricing.Some(12.0)}
	for i := 0; i < b.N; i++ {
		if _, err := pricing.Run(context.Background(), input); err != nil {
			b.Fatal(err)
		}
	}
}

func TestCompiledLedgerGivesTheMapsThatThePipelineMakes(t *testing.T) {
	ctx := context.Background()
	for _, total := range []float64{5, 50} {
		pipeline := codeupipe.NewNamedPipeline(fixtureledger.LedgerPipeline{})
		input := map[string]any{"total": total, "owner": "ada", "note": "no step names this key"}
		live, err := pipeline.Run(ctx, codeupipe.NewPayload(input))
		if err != nil {
			t.Fatal(err)
		}
		data := ledger.LedgerData{
			Total:    ledger.Some(total),
			Owner:    ledger.Some("ada"),
			CupOther: map[string]any{"note": "no step names this key"},
		}
		var state ledger.State
		out, err := ledger.RunObserved(ctx, data, &state)
		if err != nil {
			t.Fatal(err)
		}
		if got, want := out.ToDict(), live.ToDict(); !reflect.DeepEqual(got, want) {
			t.Errorf("total %v:\ncompiled %v\nlive     %v", total, got, want)
		}
		got, want := message(state.Errors[0].Err), message(pipeline.State().Errors()[0].Err)
		if got != want {
			t.Errorf("total %v: the Tap saw\ncompiled %v\nlive     %v", total, got, want)
		}
	}
}

type edgeSeen struct{ data []map[string]any }

type liveEdgeHook struct {
	codeupipe.HookBase
	seen *edgeSeen
}

func (h liveEdgeHook) OnError(_ context.Context, _ string, _ error, payload *codeupipe.Payload) {
	h.seen.data = append(h.seen.data, payload.ToDict())
}

type plainEdgeHook struct {
	seen *edgeSeen
	keys map[string]string
}

func (plainEdgeHook) Before(context.Context, string, *edges.EdgesData) {}
func (plainEdgeHook) After(context.Context, string, *edges.EdgesData)  {}
func (h plainEdgeHook) OnError(_ context.Context, _ string, _ error, data *edges.EdgesData) {
	h.seen.data = append(h.seen.data, plain(*data, h.keys))
}

func TestAFailedNestedPipelineLeavesTheDataAsItWas(t *testing.T) {
	keys := map[string]string{"Flag": "flag", "Wait": "wait", "Limit": "limit"}
	for _, limit := range []float64{4, 8} { // the nested pipeline sets flag to 8
		var liveSeen, plainSeen edgeSeen
		pipeline := codeupipe.NewNamedPipeline(fixtureedges.EdgesPipeline{})
		pipeline.UseHook(liveEdgeHook{seen: &liveSeen})
		live, liveErr := pipeline.Run(context.Background(), codeupipe.NewPayload(map[string]any{"limit": limit}))
		data := edges.EdgesData{Limit: edges.Some(limit)}
		out, err := edges.RunObserved(context.Background(), data, nil, plainEdgeHook{&plainSeen, keys})
		direct, directErr := edges.Run(context.Background(), data)
		if message(liveErr) != message(err) || message(liveErr) != message(directErr) || (err == nil) != (limit == 8) {
			t.Fatalf("limit %v: %v, %v, %v", limit, liveErr, err, directErr)
		}
		if !reflect.DeepEqual(liveSeen, plainSeen) {
			t.Errorf("limit %v: OnError saw %v live, and %v compiled", limit, liveSeen, plainSeen)
		}
		if err == nil && (!reflect.DeepEqual(live.ToDict(), plain(out, keys)) || out != direct) {
			t.Errorf("limit %v: live %v, compiled %v", limit, live.ToDict(), plain(out, keys))
		}
	}
}
