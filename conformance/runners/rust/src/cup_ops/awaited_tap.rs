// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::{AsyncTap, Conditions, Payload, StepFuture, Tap};

use super::YieldOnce;

/// The Tap of a case, as an async Tap: it waits, then runs it.
pub struct AwaitedTap<T>(pub T);

impl<T: Tap + Send + Sync> AsyncTap for AwaitedTap<T> {
    fn observe<'a>(&'a self, payload: &'a Payload) -> StepFuture<'a> {
        Box::pin(async move {
            YieldOnce::default().await;
            self.0.observe(payload)
        })
    }
    fn requires(&self) -> Conditions {
        self.0.requires()
    }
}
