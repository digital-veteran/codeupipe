// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use std::future::Future;
use std::pin::Pin;

use crate::conditions::Conditions;
use crate::payload::Payload;
use crate::step_error::StepError;

/// The future of an async step. It is `Send`, so that a run can move between
/// threads. Make one with `Box::pin(async move { ... })`.
pub type StepFuture<'a> = Pin<Box<dyn Future<Output = Result<(), StepError>> + Send + 'a>>;

/// A Filter that waits. Add it with `add_filter` or `add_valve`, and run the
/// pipeline with `run_async`.
pub trait AsyncFilter<P = Payload>: Send + Sync {
    fn call<'a>(&'a self, payload: &'a mut P) -> StepFuture<'a>;

    /// What the Filter needs: its step contract. Asked before `call`.
    fn requires(&self) -> Conditions<P> {
        Conditions::new()
    }

    /// What the Filter promises. Asked after `call`.
    fn ensures(&self) -> Conditions<P> {
        Conditions::new()
    }
}
