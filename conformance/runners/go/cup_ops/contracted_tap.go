// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package cup_ops

import "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"

// ContractedTap is a Tap with what the case requires. A Tap ensures nothing.
type ContractedTap struct {
	codeupipe.Tap
	Needs []codeupipe.Predicate
}

// Requires gives what the Tap of the case requires.
func (t ContractedTap) Requires() []codeupipe.Predicate { return t.Needs }
