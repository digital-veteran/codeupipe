// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package cup_ops

import (
	"context"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// ForkFilter inserts key = value into a copy, and keeps the copy at to as a map.
type ForkFilter struct {
	Key   string
	Value any
	To    string
}

func (f ForkFilter) Call(ctx context.Context, payload *codeupipe.Payload) error {
	forked := payload.Copy()
	forked.Insert(f.Key, f.Value)
	payload.Insert(f.To, forked.ToDict())
	return nil
}
