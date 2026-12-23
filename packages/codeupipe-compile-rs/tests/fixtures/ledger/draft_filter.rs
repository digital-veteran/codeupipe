// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError, Value};

/// Tries a change on a copy, keeps the copy as a map, then takes one key of it.
pub struct DraftFilter;

impl Filter for DraftFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let mut draft = payload.copy();
        let total = draft.get("total").and_then(Value::as_f64).unwrap_or(0.0);
        draft.insert("total", total * 2.0);
        draft.insert("owner", "draft");
        payload.insert("draft", draft.to_dict());
        if total > 10.0 {
            payload.merge(&draft);
        }
        Ok(())
    }
}
