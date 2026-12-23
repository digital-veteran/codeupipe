use std::process::Command;

use codeupipe::{Payload, StepError, Value};

// cup: allow-plain the one helper that the check Filters share
pub fn check(payload: &Payload, dir: &str, program: &str, args: &[&str]) -> Result<(), StepError> {
    let root = payload.get("root").and_then(Value::as_str).unwrap_or(".");
    let status = Command::new(program)
        .args(args)
        .current_dir(format!("{root}/{dir}"))
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{program} {}` failed in {dir}", args.join(" ")).into())
    }
}
