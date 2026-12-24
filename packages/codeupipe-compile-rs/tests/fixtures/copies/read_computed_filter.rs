// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError, Value};

/// Reads each computed key as its type, and writes what it saw.
pub struct ReadComputedFilter;

impl Filter for ReadComputedFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let scaled = payload.get("scaled").and_then(Value::as_f64);
        let stepped = payload.get("stepped").and_then(Value::as_f64);
        let picked = payload.get("picked").and_then(Value::as_f64);
        let above = payload.get("above").and_then(Value::as_bool);
        let size = payload.get("size").and_then(Value::as_f64);
        let count = payload.get("count").and_then(Value::as_f64);
        let small = payload.get("small").and_then(Value::as_f64);
        let maybe = payload.get("maybe").and_then(Value::as_f64);
        let greeting = payload.get("greeting").and_then(Value::as_str);
        let saw = format!(
            "{:?}",
            (scaled, stepped, picked, above, size, count, small, maybe, greeting)
        );
        payload.insert("saw_computed", saw);
        Ok(())
    }
}
