// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, Filter, KeyPredicate, KeyType, Payload, StepError, Value};

/// Pays a price, and does not pay a price of 0, which its promise finds.
pub struct PayFilter;

impl Filter for PayFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let price = payload.get("price").and_then(Value::as_f64).unwrap_or(0.0);
        if price < 0.0 {
            return Err("a price below 0".into());
        }
        if price > 0.0 {
            payload.insert("paid", true);
        }
        Ok(())
    }

    fn ensures(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("paid", Some(KeyType::Bool)))]
    }
}
