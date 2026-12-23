use codeupipe::{Filter, Payload, StepError};

use crate::check::check;

pub struct FormatFilter;

impl Filter for FormatFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        for dir in [
            "packages/codeupipe-rs",
            "packages/codeupipe-compile-rs",
            "packages/codeupipe-lint-rs",
            "packages/codeupipe-add-rs",
            "tools/parity-gate",
        ] {
            check(payload, dir, "cargo", &["fmt", "--check"])?;
        }
        Ok(())
    }
}
