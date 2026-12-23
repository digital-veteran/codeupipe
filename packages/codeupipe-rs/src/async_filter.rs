use std::future::Future;
use std::pin::Pin;

use crate::payload::Payload;
use crate::step_error::StepError;

/// The future of an async step. It is `Send`, so that a run can move between
/// threads. Make one with `Box::pin(async move { ... })`.
pub type StepFuture<'a> = Pin<Box<dyn Future<Output = Result<(), StepError>> + Send + 'a>>;

/// A Filter that waits. It goes in an `AsyncPipeline`.
pub trait AsyncFilter<P = Payload>: Send + Sync {
    fn call<'a>(&'a self, payload: &'a mut P) -> StepFuture<'a>;
}
