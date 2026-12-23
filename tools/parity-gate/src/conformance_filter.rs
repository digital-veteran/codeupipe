// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError};

use crate::check::check;

pub struct ConformanceFilter;

impl Filter for ConformanceFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        // Windows names the interpreter `python`, also in a venv.
        let python = if cfg!(windows) { "python" } else { "python3" };
        // The compiled target uses the built compiler.
        check(
            payload,
            "packages/codeupipe-compile-rs",
            "cargo",
            &["build", "--release", "--locked", "--quiet"],
        )?;
        check(
            payload,
            ".",
            python,
            &[
                "conformance/run.py",
                "rust:run",
                "rust:run_async",
                "rust:static",
                "go:run",
                "go:static",
            ],
        )
    }
}
