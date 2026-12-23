// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Map, Payload, StepError, Value};

pub struct StampFilter;

impl Filter for StampFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let owner = payload
            .get("owner")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_uppercase();
        payload.merge(&Payload::from_map(Map::from([
            ("stamp", Value::from(owner)),
            ("count", Value::from(1.0)),
        ])));
        payload.merge(&Payload::from_map(Map::from([("ratio", 0.5)])));
        Ok(())
    }
}
