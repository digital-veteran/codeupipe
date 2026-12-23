// Async steps in a Pipeline: run_async, and what run refuses.
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use codeupipe::*;

/// A small executor for the tests: the crate brings none.
fn block_on<F: Future>(future: F) -> F::Output {
    const VTABLE: RawWakerVTable = RawWakerVTable::new(
        |_| RawWaker::new(std::ptr::null(), &VTABLE),
        |_| {},
        |_| {},
        |_| {},
    );
    // SAFETY: each function of the table ignores its pointer.
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);
    loop {
        if let Poll::Ready(out) = future.as_mut().poll(&mut context) {
            return out;
        }
    }
}

/// Pending one time, so that a run really stops and goes on.
struct Yield(bool);
impl Future for Yield {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

struct AddFilter;
impl Filter for AddFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let n = payload.get("n").and_then(Value::as_f64).unwrap_or(0.0);
        if n > 100.0 {
            return Err("too large".into());
        }
        payload.insert("n", n + 1.0);
        Ok(())
    }
}
struct SlowAddFilter;
impl AsyncFilter for SlowAddFilter {
    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {
        Box::pin(async move {
            Yield(false).await;
            Filter::call(&AddFilter, payload)
        })
    }
}
struct NeverPredicate;
impl Predicate for NeverPredicate {
    fn test(&self, _payload: &Payload) -> bool {
        false
    }
}
struct FailTap;
impl AsyncTap for FailTap {
    fn observe<'a>(&'a self, _payload: &'a Payload) -> StepFuture<'a> {
        Box::pin(async { Err("tap".into()) })
    }
}
struct RecordHook(Arc<Mutex<Vec<String>>>);
impl Hook for RecordHook {
    fn before(&self, step: Option<&str>, _payload: &Payload) {
        self.0.lock().unwrap().push(format!("before {step:?}"));
    }
    fn after(&self, step: Option<&str>, _payload: &Payload) {
        self.0.lock().unwrap().push(format!("after {step:?}"));
    }
    fn on_error(&self, step: Option<&str>, _error: &StepError, payload: &Payload) {
        let n = payload.get("n").and_then(Value::as_f64);
        self.0.lock().unwrap().push(format!("error {step:?} {n:?}"));
    }
}

fn build() -> (Pipeline, Arc<Mutex<Vec<String>>>) {
    let events = Arc::new(Mutex::new(Vec::new()));
    let mut pipeline = Pipeline::new();
    pipeline.add_filter(AddFilter);
    pipeline.add_filter(SlowAddFilter);
    pipeline.add_valve(NeverPredicate, SlowAddFilter);
    pipeline.add_tap(FailTap);
    pipeline.add_filter(AddFilter);
    pipeline.use_hook(RecordHook(events.clone()));
    (pipeline, events)
}

fn input(n: f64) -> Payload {
    Payload::from_map(Map::from([("n", n)]))
}

#[test]
fn a_run_records_state_and_calls_hooks_as_pipeline_does() {
    let (pipeline, events) = build();
    let out = block_on(pipeline.run_async(&input(0.0))).unwrap();
    assert_eq!(out.get("n"), Some(&Value::from(3.0)));
    let state = pipeline.state();
    assert_eq!(
        state.executed(),
        ["AddFilter", "SlowAddFilter", "FailTap", "AddFilter#2"]
    );
    assert_eq!(state.skipped(), ["SlowAddFilter#2"]);
    assert_eq!(state.errors()[0].0, "FailTap");
    // before and after: the pipeline, and each step but the Tap.
    assert_eq!(events.lock().unwrap().len(), 10);
}

#[test]
fn a_failure_stops_the_run_and_reaches_the_hooks() {
    let (pipeline, events) = build();
    assert!(block_on(pipeline.run_async(&input(101.0))).is_err());
    assert_eq!(
        events.lock().unwrap()[2..],
        [
            "error Some(\"AddFilter\") Some(101.0)",
            "error None Some(101.0)"
        ]
    );
    assert!(pipeline.state().executed().is_empty());
}

struct InnerPipeline;
impl NamedPipeline for InnerPipeline {
    fn add_steps(&self, _pipeline: &mut Pipeline) {}
}

#[test]
fn a_failure_in_a_nested_pipeline_leaves_the_outer_payload() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let mut inner = Pipeline::named(InnerPipeline);
    inner.add_filter(AddFilter);
    inner.add_filter(SlowAddFilter);
    let mut outer = Pipeline::new();
    outer.add_pipeline(inner);
    outer.use_hook(RecordHook(events.clone()));
    assert_eq!(outer.labels(), ["InnerPipeline"]);
    assert!(block_on(outer.run_async(&input(100.0))).is_err());
    assert_eq!(
        events.lock().unwrap()[2],
        "error Some(\"InnerPipeline\") Some(100.0)"
    );
}

#[test]
fn one_pipeline_serves_many_threads() {
    fn send<T: Send>(value: T) -> T {
        value
    }
    let pipeline = Arc::new(build().0);
    let threads: Vec<_> = (0..8)
        .map(|n| {
            let pipeline = pipeline.clone();
            std::thread::spawn(move || {
                block_on(send(pipeline.run_async(&input(f64::from(n)))))
                    .unwrap()
                    .get("n")
                    .cloned()
            })
        })
        .collect();
    for (n, thread) in threads.into_iter().enumerate() {
        assert_eq!(thread.join().unwrap(), Some(Value::from(n as f64 + 3.0)));
    }
}

#[test]
fn run_refuses_an_async_step_before_any_step_runs() {
    let (pipeline, events) = build();
    let error = pipeline.run(&input(0.0)).unwrap_err();
    let refused = error.downcast_ref::<AsyncStepInSyncRun>().unwrap();
    assert_eq!(refused.step, "SlowAddFilter");
    assert!(events.lock().unwrap().is_empty());
    assert!(pipeline.state().executed().is_empty());
}

#[test]
fn run_refuses_an_async_step_in_a_nested_pipeline() {
    let mut inner = Pipeline::named(InnerPipeline);
    inner.add_tap(FailTap);
    let mut outer = Pipeline::new();
    outer.add_filter(AddFilter);
    outer.add_pipeline(inner);
    assert!(outer
        .run_with_state(&input(0.0), &mut State::new())
        .is_err());
    assert!(block_on(outer.run_async(&input(0.0))).is_ok());
}

#[test]
fn run_async_runs_a_pipeline_of_sync_steps() {
    let mut pipeline = Pipeline::new();
    pipeline.add_filter(AddFilter);
    let out = block_on(pipeline.run_async(&input(0.0))).unwrap();
    assert_eq!(
        out.get("value"),
        pipeline.run(&input(0.0)).unwrap().get("value")
    );
}

/// Records each event after it has really waited.
struct SlowRecordHook(Arc<Mutex<Vec<String>>>);
impl AsyncHook for SlowRecordHook {
    fn before<'a>(&'a self, step: Option<&'a str>, _payload: &'a Payload) -> HookFuture<'a> {
        Box::pin(async move {
            Yield(false).await;
            self.0.lock().unwrap().push(format!("before {step:?}"));
        })
    }
    fn after<'a>(&'a self, step: Option<&'a str>, _payload: &'a Payload) -> HookFuture<'a> {
        Box::pin(async move {
            Yield(false).await;
            self.0.lock().unwrap().push(format!("after {step:?}"));
        })
    }
    fn on_error<'a>(
        &'a self,
        step: Option<&'a str>,
        _error: &'a StepError,
        payload: &'a Payload,
    ) -> HookFuture<'a> {
        Box::pin(async move {
            Yield(false).await;
            let n = payload.get("n").and_then(Value::as_f64);
            self.0.lock().unwrap().push(format!("error {step:?} {n:?}"));
        })
    }
}

struct SilentHook;
impl AsyncHook for SilentHook {}

#[test]
fn run_async_tells_an_async_hook_what_it_tells_a_sync_one() {
    for n in [1.0, 500.0] {
        let (sync_seen, async_seen) = (Arc::default(), Arc::default());
        let mut sync = Pipeline::new();
        sync.add_valve(NeverPredicate, AddFilter);
        sync.add_filter(AddFilter);
        sync.use_hook(RecordHook(Arc::clone(&sync_seen)));
        let mut waiting = Pipeline::new();
        waiting.add_valve(NeverPredicate, AddFilter);
        waiting.add_filter(AddFilter);
        waiting.use_hook(SlowRecordHook(Arc::clone(&async_seen)));
        waiting.use_hook(SilentHook);

        let input = Payload::from_map(Map::from([("n", n)]));
        let ran = sync.run(&input).is_ok();
        assert_eq!(block_on(waiting.run_async(&input)).is_ok(), ran);
        let sync_seen: &Mutex<Vec<String>> = &sync_seen;
        assert_eq!(*async_seen.lock().unwrap(), *sync_seen.lock().unwrap());
    }
}

/// A pipeline whose only async work is its Hook.
struct HookedPipeline(Arc<Mutex<Vec<String>>>);
impl NamedPipeline for HookedPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(AddFilter);
        pipeline.use_hook(SlowRecordHook(Arc::clone(&self.0)));
    }
}

#[test]
fn run_refuses_an_async_hook_before_any_step_also_in_a_nested_pipeline() {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let inner = Pipeline::named(HookedPipeline(Arc::clone(&seen)));
    let error = inner.run(&Payload::new()).unwrap_err();
    assert_eq!(
        error.downcast_ref::<AsyncStepInSyncRun>().unwrap().step,
        "hook SlowRecordHook"
    );

    let mut outer = Pipeline::new();
    outer.add_filter(AddFilter);
    outer.add_pipeline(inner);
    assert!(outer.run(&Payload::new()).is_err());
    assert!(outer.state().executed().is_empty());
    assert!(seen.lock().unwrap().is_empty());
    block_on(outer.run_async(&Payload::new())).unwrap();
    assert!(!seen.lock().unwrap().is_empty());
}
