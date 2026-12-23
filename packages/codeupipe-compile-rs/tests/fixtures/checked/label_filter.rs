// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, Filter, KeyPredicate, Payload, StepError, Value};

/// Writes a label for a name.
pub struct LabelFilter;

impl Filter for LabelFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let name = payload.get("name").and_then(Value::as_str).unwrap_or("");
        payload.insert("label", format!("for {name}"));
        Ok(())
    }

    fn requires(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("price", None))]
    }

    fn ensures(&self) -> Conditions {
        Conditions::new()
    }
}
