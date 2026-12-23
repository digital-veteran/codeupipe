// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use std::error::Error;
use std::fmt;

/// A condition of a step contract was false. It is a failure of the step, and
/// comes as a `StepError`: `error.downcast_ref::<StepContractError>()`.
///
/// It names the condition and never the value, which could be private.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepContractError {
    /// The label of the step, or of the pipeline.
    pub step: String,
    /// `requires` or `ensures`.
    pub side: &'static str,
    /// The condition: `KeyPredicate(price, number)`, or the name of its type.
    pub condition: String,
}

impl fmt::Display for StepContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.step, self.side, self.condition)
    }
}

impl Error for StepContractError {}
