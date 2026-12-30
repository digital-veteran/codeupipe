// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
//! What the runner asks of a pipeline, so that one builder and one report
//! serve `run` and `run_async`.
use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use codeupipe::{Filter, Hook, Payload, Pipeline, Predicate, State, StepError, Tap};

use crate::cup_ops::{AwaitedFilter, AwaitedHook, AwaitedTap, NestedPipeline};

pub trait Target: 'static {
    /// A pipeline with no steps yet.
    fn named() -> Self;
    fn filter<F: Filter + Send + Sync + 'static>(&mut self, filter: F);
    /// `filter` as an async step (`"async": true` in a case).
    fn waiting_filter<F: Filter + Send + Sync + 'static>(&mut self, filter: F);
    fn valve<Q, F>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate + Send + Sync + 'static,
        F: Filter + Send + Sync + 'static;
    /// A Valve whose Filter is an async step.
    fn waiting_valve<Q, F>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate + Send + Sync + 'static,
        F: Filter + Send + Sync + 'static;
    fn tap<T: Tap + Send + Sync + 'static>(&mut self, tap: T);
    /// `tap` as an async step.
    fn waiting_tap<T: Tap + Send + Sync + 'static>(&mut self, tap: T);
    fn pipeline(&mut self, inner: Self);
    fn hook<H: Hook + Send + Sync + 'static>(&mut self, hook: H);
    /// `hook` as an async Hook (`"hooks": "async"` in a case).
    fn waiting_hook<H: Hook + Send + Sync + 'static>(&mut self, hook: H);
    fn step_labels(&self) -> Vec<String>;
    fn run_once(&self, input: &Payload) -> Result<Payload, StepError>;
    fn run_into(&self, input: &Payload, state: &mut State) -> Result<Payload, StepError>;
    fn last_state(&self) -> State;
}

impl Target for Pipeline {
    fn named() -> Self {
        Pipeline::named(NestedPipeline)
    }
    fn filter<F: Filter + Send + Sync + 'static>(&mut self, filter: F) {
        self.add_filter(filter);
    }
    fn waiting_filter<F: Filter + Send + Sync + 'static>(&mut self, filter: F) {
        self.add_filter(AwaitedFilter(filter));
    }
    fn valve<Q, F>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate + Send + Sync + 'static,
        F: Filter + Send + Sync + 'static,
    {
        self.add_valve(predicate, filter);
    }
    fn waiting_valve<Q, F>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate + Send + Sync + 'static,
        F: Filter + Send + Sync + 'static,
    {
        self.add_valve(predicate, AwaitedFilter(filter));
    }
    fn waiting_tap<T: Tap + Send + Sync + 'static>(&mut self, tap: T) {
        self.add_tap(AwaitedTap(tap));
    }
    fn tap<T: Tap + Send + Sync + 'static>(&mut self, tap: T) {
        self.add_tap(tap);
    }
    fn pipeline(&mut self, inner: Self) {
        self.add_pipeline(inner);
    }
    fn hook<H: Hook + Send + Sync + 'static>(&mut self, hook: H) {
        self.use_hook(hook);
    }
    fn waiting_hook<H: Hook + Send + Sync + 'static>(&mut self, hook: H) {
        self.use_hook(AwaitedHook(hook));
    }
    fn step_labels(&self) -> Vec<String> {
        self.labels()
    }
    fn run_once(&self, input: &Payload) -> Result<Payload, StepError> {
        self.run(input)
    }
    fn run_into(&self, input: &Payload, state: &mut State) -> Result<Payload, StepError> {
        self.run_with_state(input, state)
    }
    fn last_state(&self) -> State {
        State::clone(&self.state())
    }
}

/// A `Pipeline` with async and sync steps in turn, the first one async,
/// so that the cases cover both and their mix.
pub struct Mixed {
    pipeline: Pipeline,
    added: usize,
}

impl Mixed {
    fn next_waits(&mut self) -> bool {
        self.added += 1;
        self.added % 2 == 1
    }
}

// cup: allow-plain an edge of the runner: it hands each call to run_async
impl Target for Mixed {
    fn named() -> Self {
        Mixed {
            pipeline: Pipeline::named(NestedPipeline),
            added: 0,
        }
    }
    fn filter<F: Filter + Send + Sync + 'static>(&mut self, filter: F) {
        if self.next_waits() {
            self.pipeline.add_filter(AwaitedFilter(filter));
        } else {
            self.pipeline.add_filter(filter);
        }
    }
    fn waiting_filter<F: Filter + Send + Sync + 'static>(&mut self, filter: F) {
        self.pipeline.add_filter(AwaitedFilter(filter));
    }
    fn valve<Q, F>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate + Send + Sync + 'static,
        F: Filter + Send + Sync + 'static,
    {
        if self.next_waits() {
            self.pipeline.add_valve(predicate, AwaitedFilter(filter));
        } else {
            self.pipeline.add_valve(predicate, filter);
        }
    }
    fn waiting_valve<Q, F>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate + Send + Sync + 'static,
        F: Filter + Send + Sync + 'static,
    {
        self.pipeline.add_valve(predicate, AwaitedFilter(filter));
    }
    fn waiting_tap<T: Tap + Send + Sync + 'static>(&mut self, tap: T) {
        self.pipeline.add_tap(AwaitedTap(tap));
    }
    fn tap<T: Tap + Send + Sync + 'static>(&mut self, tap: T) {
        if self.next_waits() {
            self.pipeline.add_tap(AwaitedTap(tap));
        } else {
            self.pipeline.add_tap(tap);
        }
    }
    fn pipeline(&mut self, inner: Self) {
        self.pipeline.add_pipeline(inner.pipeline);
    }
    fn hook<H: Hook + Send + Sync + 'static>(&mut self, hook: H) {
        self.pipeline.use_hook(hook);
    }
    fn waiting_hook<H: Hook + Send + Sync + 'static>(&mut self, hook: H) {
        self.pipeline.use_hook(AwaitedHook(hook));
    }
    fn step_labels(&self) -> Vec<String> {
        self.pipeline.labels()
    }
    fn run_once(&self, input: &Payload) -> Result<Payload, StepError> {
        block_on(self.pipeline.run_async(input))
    }
    fn run_into(&self, input: &Payload, state: &mut State) -> Result<Payload, StepError> {
        block_on(self.pipeline.run_async_with_state(input, state))
    }
    fn last_state(&self) -> State {
        State::clone(&self.pipeline.state())
    }
}

struct Spin;

impl Wake for Spin {
    fn wake(self: Arc<Self>) {}
}

/// The smallest executor: the crate brings none, and the steps of the cases
/// are ready again at once.
// cup: allow-plain the executor of the runner
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(Spin));
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}
