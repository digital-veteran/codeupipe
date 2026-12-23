// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError, Value};

/// a copy, with key = value inserted, kept at `to` as a map
pub struct ForkFilter {
    pub key: String,
    pub value: Value,
    pub to: String,
}

impl Filter for ForkFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let mut forked = payload.copy();
        forked.insert(self.key.as_str(), self.value.clone());
        payload.insert(self.to.as_str(), forked.to_dict());
        Ok(())
    }
}
