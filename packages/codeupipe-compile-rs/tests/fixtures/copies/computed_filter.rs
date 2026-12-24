// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError, Value};

/// Writes values in the ways that a step computes them. The names are bound again with other types.
pub struct ComputedFilter {
    pub rate: f64,
}

impl Filter for ComputedFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let number = payload.get("number").and_then(Value::as_f64);
        if let Some(number) = number {
            payload.insert("scaled", number * self.rate);
        }
        let number = number.map(|value| value + 1.0).unwrap_or(0.0);
        payload.insert("stepped", number.max(2.0).round());
        let picked = match payload.get("flag").and_then(Value::as_bool) {
            Some(true) => number,
            Some(false) => -1.0,
            None => return Err("there is no flag".into()),
        };
        payload.insert("picked", picked);
        let number = number > 1.0;
        payload.insert("above", number);
        let text = payload.get("text").and_then(Value::as_str);
        let text = text.ok_or("there is no text")?.to_owned();
        let size = text.len();
        payload.insert("size", size);
        let count = 3;
        payload.insert("count", count);
        payload.insert("small", size as u8);
        payload.insert("maybe", text.parse::<f64>().ok());
        payload.insert("greeting", text + "!");
        Ok(())
    }
}
