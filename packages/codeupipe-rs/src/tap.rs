// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use crate::conditions::Conditions;
use crate::payload::Payload;
use crate::step_error::StepError;

/// Tap: reads the data as it goes by. It does not write to the Payload.
/// A Tap failure is recorded in State and never stops the run.
pub trait Tap<P = Payload>: Send + Sync {
    fn observe(&self, payload: &P) -> Result<(), StepError>;

    /// What the Tap needs: its step contract. Asked before `observe`.
    fn requires(&self) -> Conditions<P> {
        Conditions::new()
    }
}
