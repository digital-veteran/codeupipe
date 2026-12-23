// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, Payload, StepError, Tap};

use super::Contract;

/// A Tap with the step contract of the case
pub struct ContractedTap<T> {
    pub tap: T,
    pub contract: Contract,
}

impl<T: Tap> Tap for ContractedTap<T> {
    fn observe(&self, payload: &Payload) -> Result<(), StepError> {
        self.tap.observe(payload)
    }
    fn requires(&self) -> Conditions {
        Contract::conditions(&self.contract.requires)
    }
}
