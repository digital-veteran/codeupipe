// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package cup_ops

import "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"

// ContractedFilter is a Filter with the step contract of the case.
type ContractedFilter struct {
	codeupipe.Filter
	Contract
}
