// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{AsyncHook, Hook, HookFuture, Payload, StepError};

use super::YieldOnce;

/// A Hook of the vocabulary as an async Hook (`"hooks": "async"` in a case).
pub struct AwaitedHook<H>(pub H);

impl<H: Hook> AsyncHook for AwaitedHook<H> {
    fn before<'a>(&'a self, step: Option<&'a str>, payload: &'a Payload) -> HookFuture<'a> {
        Box::pin(async move {
            YieldOnce::default().await;
            self.0.before(step, payload);
        })
    }

    fn after<'a>(&'a self, step: Option<&'a str>, payload: &'a Payload) -> HookFuture<'a> {
        Box::pin(async move {
            YieldOnce::default().await;
            self.0.after(step, payload);
        })
    }

    fn on_error<'a>(
        &'a self,
        step: Option<&'a str>,
        error: &'a StepError,
        payload: &'a Payload,
    ) -> HookFuture<'a> {
        Box::pin(async move {
            YieldOnce::default().await;
            self.0.on_error(step, error, payload);
        })
    }
}
