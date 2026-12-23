// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError, Value};

/// Adds "seen" to the list of tags.
pub struct AddTagFilter;

impl Filter for AddTagFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let mut tags = payload
            .get("tags")
            .and_then(Value::as_list)
            .map(<[Value]>::to_vec)
            .unwrap_or_default();
        tags.push(Value::from("seen"));
        payload.insert("tags", Value::List(tags));
        Ok(())
    }
}
