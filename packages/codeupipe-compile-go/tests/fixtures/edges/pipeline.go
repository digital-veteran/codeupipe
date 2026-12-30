// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

// Package edges has shapes of Go that are easy to write wrong as plain code.
package edges

import (
	stdcontext "context"
	"errors"
	clock "time"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

type FlagFilter struct{ Bit uint }

func (f FlagFilter) Call(_ stdcontext.Context, payload *codeupipe.Payload) error {
	payload.Insert("flag", 1<<f.Bit)
	payload.Insert("wait", clock.Second.String())
	return nil
}

type LimitFilter struct{}

func (LimitFilter) Call(_ stdcontext.Context, payload *codeupipe.Payload) error {
	flag, _ := payload.Get("flag").(float64)
	limit, _ := payload.Get("limit").(float64)
	if flag > limit {
		return errors.New("over the limit")
	}
	return nil
}

type FlagSteps struct{}

func (FlagSteps) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.AddFilter(FlagFilter{Bit: 3})
	pipeline.AddFilter(LimitFilter{})
}

type EdgesPipeline struct{}

func (EdgesPipeline) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.AddFilter(FlagFilter{Bit: 1})
	pipeline.AddPipeline(codeupipe.NewNamedPipeline(FlagSteps{}))
}
