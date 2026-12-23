// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Map, Payload, StepError, Value};

/// Writes a nested object, a count, a flag from has, and a copy of the owner.
pub struct SummaryFilter;

impl Filter for SummaryFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let count = payload
            .get("tags")
            .and_then(Value::as_list)
            .map_or(0, <[Value]>::len);
        let owner = payload.get("owner").cloned().unwrap_or(Value::Null);
        payload.insert("count", count);
        payload.insert("first_run", 1);
        payload.insert("noted", payload.has("note"));
        payload.insert("summary", Map::from([("owner", owner.clone())]));
        payload.insert("copy", owner);
        Ok(())
    }
}
