use codeupipe::{AsyncFilter, Payload, StepFuture, Value};

/// An async Filter: it waits, then takes the discount. Its setting is on the instance.
pub struct DiscountFilter {
    rate: f64,
}

impl DiscountFilter {
    pub fn new(rate: f64) -> Self {
        DiscountFilter { rate }
    }
}

impl AsyncFilter for DiscountFilter {
    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {
        Box::pin(async move {
            std::future::ready(()).await;
            let price =
                payload.get("price").and_then(Value::as_f64).unwrap_or(0.0) * (1.0 - self.rate);
            payload.insert("price", (price * 100.0).round() / 100.0);
            Ok(())
        })
    }
}
