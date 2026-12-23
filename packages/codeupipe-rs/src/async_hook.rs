// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use std::future::Future;
use std::pin::Pin;

use crate::payload::Payload;
use crate::step_error::StepError;

/// The future of an async Hook method. Make one with
/// `Box::pin(async move { ... })`.
pub type HookFuture<'a> = Pin<Box<dyn Future<Output = ()> + Send + 'a>>;

/// A Hook that waits. Add it with `use_hook`, and run the pipeline with
/// `run_async`: `run` refuses it before any step runs.
///
/// Implement the methods that you need; the others do nothing. The events and
/// their order are those of `Hook`.
pub trait AsyncHook<P = Payload>: Send + Sync {
    /// Before a step, or before the pipeline starts (`step` is `None`).
    fn before<'a>(&'a self, _step: Option<&'a str>, _payload: &'a P) -> HookFuture<'a> {
        Box::pin(async {})
    }

    /// After a step, or after the pipeline ends (`step` is `None`).
    fn after<'a>(&'a self, _step: Option<&'a str>, _payload: &'a P) -> HookFuture<'a> {
        Box::pin(async {})
    }

    /// When a Filter fails: for the step, then for the pipeline (`step` is `None`).
    fn on_error<'a>(
        &'a self,
        _step: Option<&'a str>,
        _error: &'a StepError,
        _payload: &'a P,
    ) -> HookFuture<'a> {
        Box::pin(async {})
    }
}
