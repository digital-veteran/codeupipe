// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, Filter, Payload, StepError};

use super::Contract;

/// A Filter with the step contract of the case
pub struct ContractedFilter<F> {
    pub filter: F,
    pub contract: Contract,
}

impl<F: Filter> Filter for ContractedFilter<F> {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        self.filter.call(payload)
    }
    fn requires(&self) -> Conditions {
        Contract::conditions(&self.contract.requires)
    }
    fn ensures(&self) -> Conditions {
        Contract::conditions(&self.contract.ensures)
    }
}
