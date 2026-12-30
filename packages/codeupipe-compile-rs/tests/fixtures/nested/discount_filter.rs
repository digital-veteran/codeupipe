use codeupipe::{Filter, Payload, StepError, Value};

pub struct DiscountFilter {
    pub rate: f64,
}

impl Filter for DiscountFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let price = payload.get("price").and_then(Value::as_f64).unwrap_or(0.0);
        payload.insert("price", price * (1.0 - self.rate));
        Ok(())
    }
}
