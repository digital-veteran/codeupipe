// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package pricing

import (
	"context"
	"errors"

	"github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"
)

// AuditTap fails for a price of zero, and the run goes on.
type AuditTap struct{}

func (AuditTap) Observe(ctx context.Context, payload *codeupipe.Payload) error {
	if payload.Get("price") == 0.0 {
		return errors.New("nothing to audit")
	}
	return nil
}
