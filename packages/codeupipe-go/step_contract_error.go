// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

package codeupipe

// StepContractError says that a condition of a step contract was false. It
// is a failure of the step, and Run returns it:
//
//	var broken *codeupipe.StepContractError
//	if errors.As(err, &broken) { ... }
//
// It names the condition and never the value, which could be private.
type StepContractError struct {
	// Step is the label of the step, or of the pipeline.
	Step string
	// Side is "requires" or "ensures".
	Side string
	// Condition is "KeyPredicate(price, number)", or the name of the type of
	// a Predicate of your own.
	Condition string
}

func (e *StepContractError) Error() string {
	return e.Step + " " + e.Side + " " + e.Condition
}
