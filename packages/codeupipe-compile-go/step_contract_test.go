// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipecompile_test

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"testing"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/expected/checked"
	fixturechecked "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-compile-go/tests/fixtures/checked"
	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// watchHook keeps each event with the text of the error. It is a Hook of the
// pipeline, and with *checked.CheckedData an Observer of the module.
type watchHook[P any] struct{ seen *[]string }

func (h watchHook[P]) Before(_ context.Context, step string, _ P) {
	*h.seen = append(*h.seen, "before "+step)
}
func (h watchHook[P]) After(_ context.Context, step string, _ P) {
	*h.seen = append(*h.seen, "after "+step)
}
func (h watchHook[P]) OnError(_ context.Context, step string, err error, _ P) {
	*h.seen = append(*h.seen, fmt.Sprintf("%s: %v", step, err))
}

// inputs gives each combination of the values of the keys, and of no value.
func inputs(keys []string, values map[string][]any) []map[string]any {
	made := []map[string]any{{}}
	for _, key := range keys {
		for _, input := range made {
			for _, value := range values[key] {
				more := map[string]any{key: value}
				for k, v := range input {
					more[k] = v
				}
				made = append(made, more)
			}
		}
	}
	return made
}

func TestCompiledCodeChecksStepContractsAsThePipelineDoes(t *testing.T) {
	ctx := context.Background()
	fields := map[string]string{"Extra": "extra", "Price": "price", "Items": "items", "None": "none",
		"Paid": "paid", "Qty": "qty", "Name": "name", "Label": "label"}
	var liveSeen, plainSeen []string
	pipeline := codeupipe.NewNamedPipeline(fixturechecked.CheckedPipeline{})
	pipeline.UseHook(watchHook[*codeupipe.Payload]{&liveSeen})
	errorsSeen := map[string]bool{}
	for _, input := range inputs([]string{"price", "qty", "name", "items", "extra", "none"}, map[string][]any{
		"price": {-1.0, 0.0, 5.0, 40.0, 200.0, 400.0, 1500.0, 9000.0},
		"qty":   {1.0, 90.0},
		"name":  {"Ada"},
		"items": {[]any{}, nil, 1.0},
		"extra": {map[string]any{}, []any{}, nil},
		"none":  {nil, false},
	}) {
		liveSeen, plainSeen = nil, nil
		live, liveErr := pipeline.Run(ctx, codeupipe.NewPayload(input))
		var data checked.CheckedData
		set(&data, fields, input)
		var state checked.State
		watched, watchedErr := checked.RunObserved(ctx, data, &state, watchHook[*checked.CheckedData]{&plainSeen})
		direct, directErr := checked.Run(ctx, data)
		if message(liveErr) != message(watchedErr) || message(liveErr) != message(directErr) {
			t.Fatalf("%v: %v, %v, %v", input, liveErr, watchedErr, directErr)
		}
		if !slices.Equal(liveSeen, plainSeen) {
			t.Fatalf("%v:\nlive     %q\ncompiled %q", input, liveSeen, plainSeen)
		}
		if liveErr != nil {
			errorsSeen[liveErr.Error()] = true
		} else if want := live.ToDict(); !reflect.DeepEqual(want, plain(watched, fields)) || !reflect.DeepEqual(want, plain(direct, fields)) {
			t.Fatalf("%v: live %v, compiled %v and %v", input, want, plain(watched, fields), plain(direct, fields))
		}
		was := pipeline.State()
		if !slices.Equal(was.Executed(), state.Executed) || !slices.Equal(was.Skipped(), state.Skipped) ||
			fmt.Sprint(was.Errors()) != fmt.Sprint(state.Errors) {
			t.Fatalf("%v: state %v %v, compiled %v", input, was.Executed(), was.Errors(), state)
		}
	}
	// The inputs reach each check that can fail.
	var got []string
	for text := range errorsSeen {
		got = append(got, text)
	}
	slices.Sort(got)
	want := []string{
		"CheckedPipeline ensures LimitPredicate",
		"CheckedPipeline requires KeyPredicate(extra, map)",
		"CheckedPipeline requires LimitPredicate",
		"LabelPipeline ensures KeyPredicate(label, string)",
		"LabelPipeline requires KeyPredicate(items)",
		"PayFilter ensures KeyPredicate(paid, bool)",
		"ScaleFilter ensures LimitPredicate#2",
		"ScaleFilter requires KeyPredicate(price, number)",
		"ScaleFilter requires LimitPredicate",
		"ScaleFilter#2 ensures LimitPredicate#2",
		"ScaleFilter#3 requires KeyPredicate(qty, number)",
		"a price below 0",
	}
	if !slices.Equal(got, want) {
		t.Errorf("errors %q", got)
	}
}

func TestTheCompiledErrorHasTheFieldsOfTheLiveOne(t *testing.T) {
	ctx := context.Background()
	_, liveErr := codeupipe.NewNamedPipeline(fixturechecked.CheckedPipeline{}).Run(ctx, codeupipe.NewPayload(nil))
	_, plainErr := checked.Run(ctx, checked.CheckedData{})
	var live *codeupipe.StepContractError
	var made *checked.StepContractError
	if !errors.As(liveErr, &live) || !errors.As(plainErr, &made) || *live != codeupipe.StepContractError(*made) {
		t.Fatalf("live %#v, compiled %#v", liveErr, plainErr)
	}
}
