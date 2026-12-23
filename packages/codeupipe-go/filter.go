// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.

package codeupipe

import "context"

// FilterOf changes the data of a pipeline that carries P. Call changes the
// data in place. A failure is an error, and it stops the run.
//
// A Filter can have a step contract: the methods Requires and Ensures, or one
// of them. Each run checks the Predicates that they give, before and after
// Call.
//
//	func (DiscountFilter) Requires() []codeupipe.Predicate {
//		return []codeupipe.Predicate{codeupipe.KeyPredicate{Key: "price", Type: codeupipe.KeyNumber}}
//	}
type FilterOf[P any] interface {
	Call(ctx context.Context, payload P) error
}

// Filter changes the Payload. It is the only step that writes.
//
//	type MarkBulkFilter struct{}
//
//	func (MarkBulkFilter) Call(ctx context.Context, payload *codeupipe.Payload) error {
//		payload.Insert("bulk", true)
//		return nil
//	}
type Filter = FilterOf[*Payload]
