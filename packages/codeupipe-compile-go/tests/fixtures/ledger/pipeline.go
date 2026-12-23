// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

// Package ledger uses the Payload as a whole: ToDict, Copy and Merge.
package ledger

import (
	"context"
	"fmt"
	"strings"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

type LedgerPipeline struct{}

func (LedgerPipeline) AddSteps(pipeline *codeupipe.Pipeline) {
	pipeline.AddFilter(DraftFilter{})
	pipeline.AddFilter(StampFilter{})
	pipeline.AddFilter(LabelFilter{})
	pipeline.AddTap(AuditTap{})
}

// DraftFilter tries a change on a copy, keeps the copy as a map, and takes it
// for large totals.
type DraftFilter struct{}

func (DraftFilter) Call(ctx context.Context, payload *codeupipe.Payload) error {
	draft := payload.Copy()
	total, _ := draft.Get("total").(float64)
	draft.Insert("total", total*2)
	draft.Insert("owner", "draft")
	payload.Insert("draft", draft.ToDict())
	if total > 10 {
		payload.Merge(draft)
	}
	return nil
}

type StampFilter struct{}

func (StampFilter) Call(ctx context.Context, payload *codeupipe.Payload) error {
	owner, _ := payload.Get("owner").(string)
	payload.Merge(codeupipe.NewPayload(map[string]any{"stamp": strings.ToUpper(owner), "count": 1, "empty": nil}))
	payload.Merge(codeupipe.NewPayload(map[string]any{}))
	return nil
}

// LabelFilter writes text over a key that holds a number.
type LabelFilter struct{}

func (LabelFilter) Call(ctx context.Context, payload *codeupipe.Payload) error {
	payload.Insert("count", "one")
	return nil
}

// AuditTap fails with the data in its message, so that a test can see it.
type AuditTap struct{}

func (AuditTap) Observe(ctx context.Context, payload *codeupipe.Payload) error {
	seen := payload.Copy()
	seen.Remove("draft")
	return fmt.Errorf("%v", seen.ToDict())
}
