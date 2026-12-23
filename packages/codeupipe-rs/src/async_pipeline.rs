use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use crate::async_filter::AsyncFilter;
use crate::async_tap::AsyncTap;
use crate::filter::Filter;
use crate::hook::Hook;
use crate::payload::Payload;
use crate::pipeline_data::PipelineData;
use crate::predicate::Predicate;
use crate::state::State;
use crate::step_error::StepError;
use crate::step_label::label_of;
use crate::tap::Tap;

/// What a Filter step or a Valve runs.
enum Work<P> {
    Sync(Box<dyn Filter<P> + Send + Sync>),
    Async(Box<dyn AsyncFilter<P>>),
}

enum Step<P> {
    Filter(Work<P>),
    Valve(Box<dyn Predicate<P> + Send + Sync>, Work<P>),
    Tap(Box<dyn Tap<P> + Send + Sync>),
    AsyncTap(Box<dyn AsyncTap<P>>),
    Pipeline(Box<AsyncPipeline<P>>),
}

/// The number of runs that have started, and the State of the latest one.
#[derive(Default)]
struct Runs {
    started: u64,
    last: Arc<State>,
}

/// A Pipeline for steps that wait. It takes sync and async steps, runs them in
/// order, and follows the rules of `Pipeline` for State, Hooks, Valves and
/// Taps.
///
/// It is `Send` and `Sync`, so one pipeline can serve runs on many threads.
/// It brings no async runtime: the caller's executor drives `run_async`.
pub struct AsyncPipeline<P = Payload> {
    label: String,
    steps: Vec<(String, Step<P>)>,
    uses: HashMap<String, usize>,
    hooks: Vec<Box<dyn Hook<P> + Send + Sync>>,
    runs: Mutex<Runs>,
    timing: bool,
    lineage: bool,
}

impl<P: PipelineData + Send + Sync> Default for AsyncPipeline<P> {
    fn default() -> Self {
        AsyncPipeline::new()
    }
}

// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
impl<P: PipelineData + Send + Sync> AsyncPipeline<P> {
    pub fn new() -> Self {
        AsyncPipeline {
            label: "AsyncPipeline".to_string(),
            steps: Vec::new(),
            uses: HashMap::new(),
            hooks: Vec::new(),
            runs: Mutex::new(Runs::default()),
            timing: false,
            lineage: false,
        }
    }

    /// Give the pipeline the name of `T`: its label when it is nested.
    pub fn labeled<T>() -> Self {
        let mut pipeline = AsyncPipeline::new();
        pipeline.label = label_of::<T>();
        pipeline
    }

    pub fn labels(&self) -> Vec<String> {
        self.steps.iter().map(|(label, _)| label.clone()).collect()
    }

    fn push(&mut self, base: String, step: Step<P>) {
        let count = self.uses.entry(base.clone()).or_insert(0);
        *count += 1;
        let label = if *count == 1 {
            base
        } else {
            format!("{base}#{count}")
        };
        self.steps.push((label, step));
    }

    pub fn add_filter<F: Filter<P> + Send + Sync + 'static>(&mut self, filter: F) {
        self.push(label_of::<F>(), Step::Filter(Work::Sync(Box::new(filter))));
    }

    pub fn add_async_filter<F: AsyncFilter<P> + 'static>(&mut self, filter: F) {
        self.push(label_of::<F>(), Step::Filter(Work::Async(Box::new(filter))));
    }

    pub fn add_valve<Q, F>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate<P> + Send + Sync + 'static,
        F: Filter<P> + Send + Sync + 'static,
    {
        let step = Step::Valve(Box::new(predicate), Work::Sync(Box::new(filter)));
        self.push(label_of::<F>(), step);
    }

    pub fn add_async_valve<Q, F>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate<P> + Send + Sync + 'static,
        F: AsyncFilter<P> + 'static,
    {
        let step = Step::Valve(Box::new(predicate), Work::Async(Box::new(filter)));
        self.push(label_of::<F>(), step);
    }

    pub fn add_tap<T: Tap<P> + Send + Sync + 'static>(&mut self, tap: T) {
        self.push(label_of::<T>(), Step::Tap(Box::new(tap)));
    }

    pub fn add_async_tap<T: AsyncTap<P> + 'static>(&mut self, tap: T) {
        self.push(label_of::<T>(), Step::AsyncTap(Box::new(tap)));
    }

    pub fn add_pipeline(&mut self, pipeline: AsyncPipeline<P>) {
        self.push(pipeline.label.clone(), Step::Pipeline(Box::new(pipeline)));
    }

    pub fn use_hook<H: Hook<P> + Send + Sync + 'static>(&mut self, hook: H) {
        self.hooks.push(Box::new(hook));
    }

    pub fn observe(&mut self, timing: bool, lineage: bool) {
        self.timing = timing;
        self.lineage = lineage;
    }

    fn runs(&self) -> std::sync::MutexGuard<'_, Runs> {
        self.runs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The State of the run that started last, once it has ended.
    pub fn state(&self) -> Arc<State> {
        Arc::clone(&self.runs().last)
    }

    /// Run the steps in order on a copy of `input`.
    pub async fn run_async(&self, input: &P) -> Result<P, StepError> {
        let mut state = State::new();
        self.run_async_with_state(input, &mut state).await
    }

    /// `run_async`, writing into `state`, which the caller gives.
    pub async fn run_async_with_state(&self, input: &P, state: &mut State) -> Result<P, StepError> {
        let ticket = {
            let mut runs = self.runs();
            runs.started += 1;
            runs.started
        };
        let mut payload = input.clone();
        let result = self.run_steps(&mut payload, state).await;
        let mut runs = self.runs();
        if runs.started == ticket {
            runs.last = Arc::new(state.clone());
        }
        drop(runs);
        result.map(|()| payload)
    }

    async fn run_steps(&self, payload: &mut P, state: &mut State) -> Result<(), StepError> {
        for hook in &self.hooks {
            hook.before(None, payload);
        }
        for (label, step) in &self.steps {
            match step {
                Step::Tap(tap) => {
                    if let Err(error) = tap.observe(payload) {
                        state.record_error(label, error);
                    }
                    state.mark_executed(label);
                    continue;
                }
                Step::AsyncTap(tap) => {
                    if let Err(error) = tap.observe(payload).await {
                        state.record_error(label, error);
                    }
                    state.mark_executed(label);
                    continue;
                }
                _ => {}
            }
            let started = self.timing.then(Instant::now);
            for hook in &self.hooks {
                hook.before(Some(label), payload);
            }
            let outcome = match step {
                Step::Filter(work) => run_work(work, payload).await.map(|()| true),
                Step::Valve(predicate, work) => {
                    if predicate.test(payload) {
                        run_work(work, payload).await.map(|()| true)
                    } else {
                        Ok(false)
                    }
                }
                Step::Pipeline(inner) => inner.run_nested(payload).await.map(|()| true),
                Step::Tap(_) | Step::AsyncTap(_) => unreachable!("Taps are run above"),
            };
            match outcome {
                Ok(true) => state.mark_executed(label),
                Ok(false) => state.mark_skipped(label),
                Err(error) => {
                    if let Some(started) = started {
                        state.record_timing(label, started.elapsed());
                    }
                    for hook in &self.hooks {
                        hook.on_error(Some(label), &error, payload);
                    }
                    for hook in &self.hooks {
                        hook.on_error(None, &error, payload);
                    }
                    return Err(error);
                }
            }
            for hook in &self.hooks {
                hook.after(Some(label), payload);
            }
            if let Some(started) = started {
                state.record_timing(label, started.elapsed());
            }
            if self.lineage {
                payload.stamp(label);
            }
        }
        for hook in &self.hooks {
            hook.after(None, payload);
        }
        Ok(())
    }

    /// A nested run, boxed because a future cannot hold itself. A failure
    /// inside leaves the outer Payload as it was.
    fn run_nested<'a>(
        &'a self,
        payload: &'a mut P,
    ) -> Pin<Box<dyn Future<Output = Result<(), StepError>> + Send + 'a>> {
        Box::pin(async move {
            *payload = self.run_async(payload).await?;
            Ok(())
        })
    }
}

// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
async fn run_work<P: Send + Sync>(work: &Work<P>, payload: &mut P) -> Result<(), StepError> {
    match work {
        Work::Sync(filter) => filter.call(payload),
        Work::Async(filter) => filter.call(payload).await,
    }
}
