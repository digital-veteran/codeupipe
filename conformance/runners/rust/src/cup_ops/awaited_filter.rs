// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::{AsyncFilter, Conditions, Filter, Payload, StepFuture};

use super::YieldOnce;

/// The Filter of a case, as an async Filter: it waits, then runs it.
pub struct AwaitedFilter<F>(pub F);

impl<F: Filter + Send + Sync> AsyncFilter for AwaitedFilter<F> {
    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {
        Box::pin(async move {
            YieldOnce::default().await;
            self.0.call(payload)
        })
    }
    fn requires(&self) -> Conditions {
        self.0.requires()
    }
    fn ensures(&self) -> Conditions {
        self.0.ensures()
    }
}
