// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, KeyPredicate, KeyType, Payload, StepError, Tap};

/// Fails for a list with no price. It needs a list.
pub struct ReadTap;

impl Tap for ReadTap {
    fn observe(&self, payload: &Payload) -> Result<(), StepError> {
        if payload.has("price") {
            Ok(())
        } else {
            Err("no price".into())
        }
    }

    fn requires(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("items", KeyType::List))]
    }
}
