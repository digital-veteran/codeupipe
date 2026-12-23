// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.

package cup_ops

import "github.com/orchestrate-solutions/codeupipe/packages/codeupipe-go"

// NestedPipeline is a named pipeline type, for a pipeline that is a step of
// another, or that has a step contract. The runner adds the steps of the case
// after it is made.
type NestedPipeline struct{ Contract }

func (NestedPipeline) AddSteps(pipeline *codeupipe.Pipeline) {}
