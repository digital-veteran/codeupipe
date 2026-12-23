// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package cup_ops

import (
	"context"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// ToDictFilter inserts to = ToDict().
type ToDictFilter struct {
	To string
}

func (f ToDictFilter) Call(ctx context.Context, payload *codeupipe.Payload) error {
	payload.Insert(f.To, payload.ToDict())
	return nil
}
