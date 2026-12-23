use std::error::Error;
use std::fmt;

/// `run` met an async step. No step ran. Use `run_async`, or make the step
/// sync. It comes as a `StepError`: `error.downcast_ref::<AsyncStepInSyncRun>()`.
#[derive(Debug)]
pub struct AsyncStepInSyncRun {
    /// The label of the first async step.
    pub step: String,
}

impl fmt::Display for AsyncStepInSyncRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot run async step '{}' inside run(): use run_async()",
            self.step
        )
    }
}

impl Error for AsyncStepInSyncRun {}
