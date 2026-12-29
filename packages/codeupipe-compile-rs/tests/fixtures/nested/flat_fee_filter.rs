use codeupipe::{Filter, Payload, StepError, Value};

pub struct FlatFeeFilter;

impl Filter for FlatFeeFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let price = payload.get("price").and_then(Value::as_f64).unwrap_or(0.0);
        if price < 0.0 {
            return Err("a price is not negative".into());
        }
        payload.insert("price", price + 2.0);
        Ok(())
    }
}
