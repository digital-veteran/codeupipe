// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{AsyncFilter, AsyncHook, AsyncTap, Conditions, Filter, KeyPredicate, Payload, Predicate, StepError, StepFuture, Value};

/// A Filter that waits, written as a future.
pub struct DoubleAsync;

impl AsyncFilter for DoubleAsync {
    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {
        Box::pin(async move {
            let n = payload.get("n").and_then(Value::as_f64).unwrap_or(0.0);
            payload.insert("n", n * 2.0);
            Ok(())
        })
    }
}

/// A sync Filter, which a run of async steps calls too.
pub struct AddOne;

impl Filter for AddOne {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let n = payload.get("n").and_then(Value::as_f64).unwrap_or(0.0);
        payload.insert("n", n + 1.0);
        Ok(())
    }
}

/// A Predicate: asks a question, and waits for nothing.
pub struct IsSmall;

impl Predicate for IsSmall {
    fn test(&self, payload: &Payload) -> bool {
        payload.get("n").and_then(Value::as_f64).unwrap_or(0.0) < 10.0
    }
}

/// A Tap that waits and only reads.
pub struct AuditAsync;

impl AsyncTap for AuditAsync {
    fn observe<'a>(&'a self, payload: &'a Payload) -> StepFuture<'a> {
        Box::pin(async move {
            let n = payload.get("n").and_then(Value::as_f64);
            let _ = n;
            Ok(())
        })
    }
}

/// An async Filter with a step contract: `n` must be there.
pub struct CheckedAsync;

impl AsyncFilter for CheckedAsync {
    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {
        Box::pin(async move {
            payload.insert("n", 5.0);
            Ok(())
        })
    }

    fn requires(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("n", None))]
    }
}

/// An async Hook: its code is not compiled, the caller's observer does its work.
pub struct LogAsyncHook;

impl AsyncHook for LogAsyncHook {}
