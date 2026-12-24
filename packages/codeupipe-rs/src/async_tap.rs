// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use crate::async_filter::StepFuture;
use crate::payload::Payload;

/// A Tap that waits. Its failure is recorded in State and never stops the run.
pub trait AsyncTap<P = Payload>: Send + Sync {
    fn observe<'a>(&'a self, payload: &'a P) -> StepFuture<'a>;
}
