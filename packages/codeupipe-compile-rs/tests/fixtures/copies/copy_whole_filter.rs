// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError};

/// Copies each key with `.cloned()`.
pub struct CopyWholeFilter;

impl Filter for CopyWholeFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        if let Some(copied) = payload.get("number").cloned() {
            payload.insert("whole_number_as_number", copied.clone());
            payload.insert("whole_number_as_flag", copied.clone());
            payload.insert("whole_number_as_text", copied);
        }
        if let Some(copied) = payload.get("flag").cloned() {
            payload.insert("whole_flag_as_number", copied.clone());
            payload.insert("whole_flag_as_flag", copied.clone());
            payload.insert("whole_flag_as_text", copied);
        }
        if let Some(copied) = payload.get("text").cloned() {
            payload.insert("whole_text_as_number", copied.clone());
            payload.insert("whole_text_as_flag", copied.clone());
            payload.insert("whole_text_as_text", copied);
        }
        Ok(())
    }
}
