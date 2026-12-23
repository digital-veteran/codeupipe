// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError};

/// insert to = to_dict()
pub struct ToDictFilter {
    pub to: String,
}

impl Filter for ToDictFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let snapshot = payload.to_dict();
        payload.insert(self.to.as_str(), snapshot);
        Ok(())
    }
}
