// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::async_step_in_sync_run::AsyncStepInSyncRun;
use crate::filter_or_async_filter::FilterOrAsyncFilter;
use crate::hook::Hook;
use crate::named_pipeline::NamedPipeline;
use crate::payload::Payload;
use crate::pipeline_data::PipelineData;
use crate::predicate::Predicate;
use crate::state::State;
use crate::step_error::StepError;
use crate::step_label::label_of;
use crate::tap_or_async_tap::TapOrAsyncTap;
use crate::tap_work::TapWork;
use crate::valve::Valve;
use crate::work::Work;

/// A step that Hooks see: it runs, and its failure stops the run.
enum Gated<P> {
    Filter(Work<P>),
    Valve(Valve<P>),
    Pipeline(Box<Pipeline<P>>),
}

enum Step<P> {
    Tap(TapWork<P>),
    Gated(Gated<P>),
}

struct Labeled<P> {
    label: String,
    step: Step<P>,
}

/// Pipeline: runs the steps in order.
///
/// Filters change the Payload, Valves gate a Filter, Taps read, Hooks see the
/// lifecycle, and State records what ran. Add steps with `add_filter`,
/// `add_valve`, `add_tap` and `add_pipeline`, add Hooks with `use_hook`, and
/// run with `pipeline.run(&payload)`.
///
/// Steps can be sync or async. `run` is for sync steps; `run_async` runs both.
/// One pipeline can serve runs on many threads.
///
/// It carries a `Payload` unless you give it a type of your own
/// (`Pipeline<Order>`, see `PipelineData`).
pub struct Pipeline<P = Payload> {
    label: String,
    steps: Vec<Labeled<P>>,
    uses: HashMap<String, usize>,
    hooks: Vec<Box<dyn Hook<P>>>,
    runs: Runs,
    timing: bool,
    lineage: bool,
    /// The label of the first async step, which `run` refuses.
    first_async: Option<String>,
}

/// The runs of a pipeline. Each run writes into a State of its own; this
/// keeps the State of the run that started last, for `state()`.
#[derive(Default)]
struct Runs {
    /// The number of runs that have started; a run's number is its ticket.
    started: AtomicU64,
    kept: Mutex<Kept>,
}

#[derive(Default)]
struct Kept {
    /// The State of the run that started last, and that has ended.
    last: Arc<State>,
    /// A State that no run and no reader has, kept for its storage.
    spare: Option<State>,
}

// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
impl Runs {
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn start(&self) -> u64 {
        self.started.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// A State for a run, with the storage of an earlier one when there is one.
    fn new_state(&self) -> State {
        let mut state = self.kept().spare.take().unwrap_or_default();
        state.reset();
        state
    }

    /// Keep `state` as the State of the pipeline, unless a run that started
    /// later has ended already (a run inside this run).
    fn end(&self, ticket: u64, state: State) {
        let mut kept = self.kept();
        if ticket != self.started.load(Ordering::Relaxed) {
            kept.spare = Some(state);
            return;
        }
        let earlier = std::mem::replace(&mut kept.last, Arc::new(state));
        if let Ok(earlier) = Arc::try_unwrap(earlier) {
            kept.spare = Some(earlier);
        }
    }
}

impl<P: PipelineData> Default for Pipeline<P> {
    fn default() -> Self {
        Pipeline::new()
    }
}

impl<P> fmt::Debug for Pipeline<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pipeline")
            .field("label", &self.label)
            .field("steps", &self.labels())
            .finish()
    }
}

impl<P> Pipeline<P> {
    /// The label of each step, in order.
    pub fn labels(&self) -> Vec<String> {
        self.steps.iter().map(|step| step.label.clone()).collect()
    }
}

// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
impl<P: PipelineData> Pipeline<P> {
    /// A pipeline with no name. Nested, its label is `Pipeline`.
    pub fn new() -> Self {
        Pipeline {
            label: "Pipeline".to_string(),
            steps: Vec::new(),
            uses: HashMap::new(),
            hooks: Vec::new(),
            runs: Runs::default(),
            timing: false,
            lineage: false,
            first_async: None,
        }
    }

    /// The pipeline that `named` adds the steps of. Its label is the name of
    /// the type of `named`.
    pub fn named<N: NamedPipeline<P>>(named: N) -> Self {
        let mut pipeline = Pipeline::new();
        pipeline.label = label_of::<N>();
        named.add_steps(&mut pipeline);
        pipeline
    }

    /// The State of the run that started last, once it has ended.
    ///
    /// A State belongs to one run, and this is for a caller with one run at a
    /// time. It is a snapshot: a later run does not change it. A caller with
    /// more than one run at a time gives each run its own State
    /// (`run_with_state`).
    pub fn state(&self) -> Arc<State> {
        Arc::clone(&self.runs.kept().last)
    }

    /// The type name of the step, with a number from its second use in this pipeline.
    fn next_label(&mut self, base: String) -> String {
        let count = self.uses.entry(base.clone()).or_insert(0);
        *count += 1;
        if *count == 1 {
            base
        } else {
            format!("{base}#{count}")
        }
    }

    fn push(&mut self, base: String, step: Step<P>) {
        let label = self.next_label(base);
        self.steps.push(Labeled { label, step });
    }

    /// Add a Filter, sync or async.
    pub fn add_filter<F, K>(&mut self, filter: F)
    where
        F: FilterOrAsyncFilter<P, K>,
    {
        let work = filter.into_work();
        self.note_work(&work, label_of::<F>());
        self.push(label_of::<F>(), Step::Gated(Gated::Filter(work)));
    }

    /// Add a Valve: `filter` runs only when `predicate.test(payload)` is true.
    ///
    /// The condition comes first, then the Filter that it controls. When the
    /// test is false the Payload passes through unchanged and the step is
    /// recorded as skipped. The step has the label of its Filter.
    pub fn add_valve<Q, F, K>(&mut self, predicate: Q, filter: F)
    where
        Q: Predicate<P> + 'static,
        F: FilterOrAsyncFilter<P, K>,
    {
        let work = filter.into_work();
        self.note_work(&work, label_of::<F>());
        let valve = Valve {
            predicate: Box::new(predicate),
            filter: work,
        };
        self.push(label_of::<F>(), Step::Gated(Gated::Valve(valve)));
    }

    /// Add a Tap, sync or async.
    pub fn add_tap<T, K>(&mut self, tap: T)
    where
        T: TapOrAsyncTap<P, K>,
    {
        let tap = tap.into_tap();
        if matches!(tap, TapWork::Async(_)) {
            self.note_async(label_of::<T>());
        }
        self.push(label_of::<T>(), Step::Tap(tap));
    }

    /// Nest a Pipeline as one step of this Pipeline.
    pub fn add_pipeline(&mut self, pipeline: Pipeline<P>) {
        if let Some(label) = &pipeline.first_async {
            self.note_async(label.clone());
        }
        self.push(
            pipeline.label.clone(),
            Step::Gated(Gated::Pipeline(Box::new(pipeline))),
        );
    }

    fn note_work(&mut self, work: &Work<P>, label: String) {
        if matches!(work, Work::Async(_)) {
            self.note_async(label);
        }
    }

    fn note_async(&mut self, label: String) {
        self.first_async.get_or_insert(label);
    }

    fn refuse_async(&self) -> Result<(), StepError> {
        match &self.first_async {
            Some(step) => Err(Box::new(AsyncStepInSyncRun { step: step.clone() })),
            None => Ok(()),
        }
    }

    /// Add a Hook.
    pub fn use_hook<H: Hook<P> + 'static>(&mut self, hook: H) {
        self.hooks.push(Box::new(hook));
    }

    /// Turn timing (the time of each step, in State) and lineage (labels on
    /// the Payload) on or off. Both are off by default.
    pub fn observe(&mut self, timing: bool, lineage: bool) {
        self.timing = timing;
        self.lineage = lineage;
    }

    /// Run the steps in order on a copy of `input`, and return the result.
    ///
    /// A Filter failure stops the run and is returned after the Hooks have
    /// seen it. A Tap failure is recorded in State and the run continues.
    /// The run writes into a new State, which `state()` gives afterwards.
    ///
    /// It takes `&self`: a step can hold the pipeline that it is in (an `Arc`)
    /// and run it again, and each run has its own State.
    ///
    /// With an async step it runs nothing, and fails with `AsyncStepInSyncRun`.
    pub fn run(&self, input: &P) -> Result<P, StepError> {
        self.refuse_async()?;
        let ticket = self.runs.start();
        let mut state = self.runs.new_state();
        let mut payload = input.clone(); // the caller's value is not changed
        let result = self.run_steps(&mut payload, &mut state);
        self.runs.end(ticket, state);
        result.map(|()| payload)
    }

    /// `run`, writing into `state`, which the caller gives. A caller with more
    /// than one run at a time gives each run its own State.
    pub fn run_with_state(&self, input: &P, state: &mut State) -> Result<P, StepError> {
        self.refuse_async()?;
        let ticket = self.runs.start();
        let mut payload = input.clone(); // the caller's value is not changed
        let result = self.run_steps(&mut payload, state);
        self.runs.end(ticket, state.clone());
        result.map(|()| payload)
    }

    /// `run` for a pipeline with async steps; it runs sync steps too. The
    /// crate brings no async runtime: your executor drives the future.
    pub async fn run_async(&self, input: &P) -> Result<P, StepError>
    where
        P: Send + Sync,
    {
        let ticket = self.runs.start();
        let mut state = self.runs.new_state();
        let mut payload = input.clone();
        let result = self.run_steps_async(&mut payload, &mut state).await;
        self.runs.end(ticket, state);
        result.map(|()| payload)
    }

    /// `run_async`, writing into `state`, which the caller gives.
    pub async fn run_async_with_state(&self, input: &P, state: &mut State) -> Result<P, StepError>
    where
        P: Send + Sync,
    {
        let ticket = self.runs.start();
        let mut payload = input.clone();
        let result = self.run_steps_async(&mut payload, state).await;
        self.runs.end(ticket, state.clone());
        result.map(|()| payload)
    }

    fn run_steps(&self, payload: &mut P, state: &mut State) -> Result<(), StepError> {
        self.begin(payload);
        for Labeled { label, step } in &self.steps {
            let gated = match step {
                Step::Tap(TapWork::Sync(tap)) => {
                    Self::tapped(state, label, tap.observe(payload));
                    continue;
                }
                Step::Tap(TapWork::Async(_)) => unreachable!("run refuses async steps"),
                Step::Gated(gated) => gated,
            };
            let started = self.before_step(label, payload);
            let outcome = run_gated(gated, payload);
            self.after_step(label, started, outcome, payload, state)?;
        }
        self.finish(payload);
        Ok(())
    }

    async fn run_steps_async(&self, payload: &mut P, state: &mut State) -> Result<(), StepError>
    where
        P: Send + Sync,
    {
        self.begin(payload);
        for Labeled { label, step } in &self.steps {
            let gated = match step {
                Step::Tap(TapWork::Sync(tap)) => {
                    Self::tapped(state, label, tap.observe(payload));
                    continue;
                }
                Step::Tap(TapWork::Async(tap)) => {
                    Self::tapped(state, label, tap.observe(payload).await);
                    continue;
                }
                Step::Gated(gated) => gated,
            };
            let started = self.before_step(label, payload);
            let outcome = run_gated_async(gated, payload).await;
            self.after_step(label, started, outcome, payload, state)?;
        }
        self.finish(payload);
        Ok(())
    }

    fn begin(&self, payload: &P) {
        for hook in &self.hooks {
            hook.before(None, payload);
        }
    }

    fn finish(&self, payload: &P) {
        for hook in &self.hooks {
            hook.after(None, payload);
        }
    }

    fn tapped(state: &mut State, label: &str, result: Result<(), StepError>) {
        if let Err(error) = result {
            state.record_error(label, error);
        }
        state.mark_executed(label);
    }

    fn before_step(&self, label: &str, payload: &P) -> Option<Instant> {
        let started = self.timing.then(Instant::now);
        for hook in &self.hooks {
            hook.before(Some(label), payload);
        }
        started
    }

    fn after_step(
        &self,
        label: &str,
        started: Option<Instant>,
        outcome: Result<bool, StepError>,
        payload: &mut P,
        state: &mut State,
    ) -> Result<(), StepError> {
        match outcome {
            Ok(true) => state.mark_executed(label),
            Ok(false) => state.mark_skipped(label),
            Err(error) => {
                if let Some(started) = started {
                    state.record_timing(label, started.elapsed());
                }
                // The failing step first, then the pipeline: on_error
                // fires at both levels, as before and after do.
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
        Ok(())
    }

    /// A nested async run, boxed because a future cannot hold itself.
    fn run_nested<'a>(
        &'a self,
        payload: &'a mut P,
    ) -> Pin<Box<dyn Future<Output = Result<(), StepError>> + Send + 'a>>
    where
        P: Send + Sync,
    {
        Box::pin(async move {
            *payload = self.run_async(payload).await?;
            Ok(())
        })
    }
}

/// Run one step that Hooks see. `Ok(false)` is a Valve that skipped its Filter.
// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
fn run_gated<P: PipelineData>(gated: &Gated<P>, payload: &mut P) -> Result<bool, StepError> {
    match gated {
        Gated::Filter(work) => run_work(work, payload).map(|()| true),
        Gated::Valve(valve) if !valve.predicate.test(payload) => Ok(false),
        Gated::Valve(valve) => run_work(&valve.filter, payload).map(|()| true),
        Gated::Pipeline(inner) => {
            // A run of its own, with its own State: a failure inside leaves this
            // Payload as it was.
            *payload = inner.run(payload)?;
            Ok(true)
        }
    }
}

// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
fn run_work<P>(work: &Work<P>, payload: &mut P) -> Result<(), StepError> {
    match work {
        Work::Sync(filter) => filter.call(payload),
        Work::Async(_) => unreachable!("run refuses async steps"),
    }
}

// cup: allow-plain a primitive itself: the framework makes the primitives, so it is not written with them
async fn run_gated_async<P: PipelineData + Send + Sync>(
    gated: &Gated<P>,
    payload: &mut P,
) -> Result<bool, StepError> {
    let work = match gated {
        Gated::Filter(work) => work,
        Gated::Valve(valve) if !valve.predicate.test(payload) => return Ok(false),
        Gated::Valve(valve) => &valve.filter,
        Gated::Pipeline(inner) => return inner.run_nested(payload).await.map(|()| true),
    };
    match work {
        Work::Sync(filter) => filter.call(payload)?,
        Work::Async(filter) => filter.call(payload).await?,
    }
    Ok(true)
}
