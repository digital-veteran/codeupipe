// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError, Value};

/// Copies each key that has its type.
pub struct CopyTypedFilter;

impl Filter for CopyTypedFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        if let Some(copied) = payload.get("number").and_then(Value::as_f64) {
            payload.insert("typed_number_as_number", copied);
            payload.insert("typed_number_as_flag", copied);
            payload.insert("typed_number_as_text", copied);
        }
        if let Some(copied) = payload.get("flag").and_then(Value::as_bool) {
            payload.insert("typed_flag_as_number", copied);
            payload.insert("typed_flag_as_flag", copied);
            payload.insert("typed_flag_as_text", copied);
        }
        if let Some(copied) = payload
            .get("text")
            .and_then(Value::as_str)
            .map(String::from)
        {
            payload.insert("typed_text_as_number", copied.clone());
            payload.insert("typed_text_as_flag", copied.clone());
            payload.insert("typed_text_as_text", copied);
        }
        Ok(())
    }
}
