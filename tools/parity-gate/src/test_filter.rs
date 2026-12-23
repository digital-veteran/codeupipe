use codeupipe::{Filter, Payload, StepError};

use crate::check::check;

pub struct TestFilter;

impl Filter for TestFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        for dir in [
            "packages/codeupipe-rs",
            "packages/codeupipe-compile-rs",
            "packages/codeupipe-lint-rs",
            "packages/codeupipe-add-rs",
            "tools/parity-gate",
        ] {
            check(payload, dir, "cargo", &["test", "-q"])?;
        }
        Ok(())
    }
}
