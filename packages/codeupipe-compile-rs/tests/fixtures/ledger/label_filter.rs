// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError};

/// Writes text over a key that holds a number.
pub struct LabelFilter;

impl Filter for LabelFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        payload.insert("count", "one");
        Ok(())
    }
}
