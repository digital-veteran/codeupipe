// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Payload, Predicate, Value};

/// True when the number of `key` is not above `most`.
pub struct LimitPredicate {
    pub key: String,
    pub most: f64,
}

impl Predicate for LimitPredicate {
    fn test(&self, payload: &Payload) -> bool {
        payload
            .get(&self.key)
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
            <= self.most
    }
}
