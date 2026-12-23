// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Payload, StepError, Tap};

/// Fails with the whole data in its message, so that a test can see it.
pub struct AuditTap;

impl Tap for AuditTap {
    fn observe(&self, payload: &Payload) -> Result<(), StepError> {
        let mut seen = payload.copy();
        seen.remove("draft");
        Err(format!("{:?}", seen.to_dict()).into())
    }
}
