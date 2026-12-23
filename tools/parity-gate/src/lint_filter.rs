use codeupipe::{Filter, Payload, StepError};

use crate::check::check;

pub struct LintFilter;

impl Filter for LintFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        check(
            payload,
            "packages/codeupipe-lint-rs",
            "cargo",
            &[
                "run",
                "--locked",
                "-q",
                "--",
                "--strict",
                "src",
                "../codeupipe-rs/src",
                "../codeupipe-compile-rs/src",
                "../codeupipe-compile-rs/tests",
                "../codeupipe-add-rs/src",
                "../../tools/parity-gate/src",
            ],
        )
    }
}
