// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package cup_ops

import "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"

// Contract is the step contract of a case. A step that embeds it has the
// methods that the runtime asks for.
type Contract struct {
	Needs    []codeupipe.Predicate
	Promises []codeupipe.Predicate
}

// Requires gives what the step of the case requires.
func (c Contract) Requires() []codeupipe.Predicate { return c.Needs }

// Ensures gives what the step of the case ensures.
func (c Contract) Ensures() []codeupipe.Predicate { return c.Promises }
