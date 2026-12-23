// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use crate::conditions::Conditions;
use crate::payload::Payload;
use crate::step_error::StepError;

/// Filter: changes the data. A failure is an `Err`, and it stops the run.
///
/// The Filter gets the Payload itself and writes to it in place. It is the
/// only step that can write: the others get `&Payload`.
pub trait Filter<P = Payload>: Send + Sync {
    fn call(&self, payload: &mut P) -> Result<(), StepError>;

    /// What the Filter needs: its step contract. Asked before `call`.
    fn requires(&self) -> Conditions<P> {
        Conditions::new()
    }

    /// What the Filter promises. Asked after `call`.
    fn ensures(&self) -> Conditions<P> {
        Conditions::new()
    }
}
