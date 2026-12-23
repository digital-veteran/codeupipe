use codeupipe::{Filter, Payload, StepError};

use crate::check::check;

pub struct ConformanceFilter;

impl Filter for ConformanceFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        check(payload, ".", "python3", &["conformance/run.py", "rust:run"])
    }
}
