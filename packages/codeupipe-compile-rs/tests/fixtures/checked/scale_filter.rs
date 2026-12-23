// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, Filter, KeyPredicate, KeyType, Payload, StepError, Value};

use super::limit_predicate::LimitPredicate;

/// Multiplies a number. Its conditions are about its settings.
pub struct ScaleFilter {
    key: String,
    by: f64,
}

impl ScaleFilter {
    pub fn new(key: &str, by: f64) -> Self {
        ScaleFilter {
            key: key.to_string(),
            by,
        }
    }
}

impl Filter for ScaleFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let scaled = payload
            .get(&self.key)
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
            * self.by;
        payload.insert(self.key.as_str(), scaled);
        Ok(())
    }

    fn requires(&self) -> Conditions {
        vec![
            Box::new(KeyPredicate::new(&self.key, KeyType::Number)),
            Box::new(LimitPredicate {
                key: self.key.clone(),
                most: 1000.0,
            }),
        ]
    }

    fn ensures(&self) -> Conditions {
        vec![
            Box::new(LimitPredicate {
                key: self.key.to_string(),
                most: 2000.0,
            }),
            Box::new(LimitPredicate {
                key: String::from("price"),
                most: 500.0,
            }),
        ]
    }
}
