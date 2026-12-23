use crate::async_filter::AsyncFilter;
use crate::async_pipeline::AsyncPipeline;
use crate::async_tap::AsyncTap;
use crate::filter::Filter;
use crate::payload::Payload;
use crate::pipeline::Pipeline;
use crate::pipeline_data::PipelineData;
use crate::predicate::Predicate;
use crate::tap::Tap;

/// A sync step that waits to be added, to either type of pipeline.
trait SyncStep<P>: Send {
    fn add_sync(self: Box<Self>, pipeline: &mut Pipeline<P>);
    fn add_async(self: Box<Self>, pipeline: &mut AsyncPipeline<P>);
}

struct FilterStep<F>(F);
struct ValveStep<Q, F>(Q, F);
struct TapStep<T>(T);

impl<P, F> SyncStep<P> for FilterStep<F>
where
    P: PipelineData + Send + Sync,
    F: Filter<P> + Send + Sync + 'static,
{
    fn add_sync(self: Box<Self>, pipeline: &mut Pipeline<P>) {
        pipeline.add_filter(self.0);
    }
    fn add_async(self: Box<Self>, pipeline: &mut AsyncPipeline<P>) {
        pipeline.add_filter(self.0);
    }
}

impl<P, Q, F> SyncStep<P> for ValveStep<Q, F>
where
    P: PipelineData + Send + Sync,
    Q: Predicate<P> + Send + Sync + 'static,
    F: Filter<P> + Send + Sync + 'static,
{
    fn add_sync(self: Box<Self>, pipeline: &mut Pipeline<P>) {
        pipeline.add_valve(self.0, self.1);
    }
    fn add_async(self: Box<Self>, pipeline: &mut AsyncPipeline<P>) {
        pipeline.add_valve(self.0, self.1);
    }
}

impl<P, T> SyncStep<P> for TapStep<T>
where
    P: PipelineData + Send + Sync,
    T: Tap<P> + Send + Sync + 'static,
{
    fn add_sync(self: Box<Self>, pipeline: &mut Pipeline<P>) {
        pipeline.add_tap(self.0);
    }
    fn add_async(self: Box<Self>, pipeline: &mut AsyncPipeline<P>) {
        pipeline.add_tap(self.0);
    }
}

type AsyncSteps<P> = Vec<Box<dyn FnOnce(&mut AsyncPipeline<P>) + Send>>;

/// Builds a `Pipeline` while the steps are sync, and an `AsyncPipeline` from
/// the first async step on. The caller does not name the type: `build()`
/// gives the one that the steps need.
///
/// ```
/// use codeupipe::{Filter, Payload, Pipeline, PipelineBuilder, StepError};
/// struct NoopFilter;
/// impl Filter for NoopFilter {
///     fn call(&self, _payload: &mut Payload) -> Result<(), StepError> { Ok(()) }
/// }
/// let pipeline: Pipeline = PipelineBuilder::new().filter(NoopFilter).build();
/// pipeline.run(&Payload::new())?;
/// # Ok::<(), StepError>(())
/// ```
///
/// A step must be `Send` and `Sync`, so that it can go in either type. For a
/// step that is not, use `Pipeline::new()`.
pub struct PipelineBuilder<P = Payload> {
    steps: Vec<Box<dyn SyncStep<P>>>,
}

/// A builder that has an async step. `build()` gives an `AsyncPipeline`.
pub struct AsyncPipelineBuilder<P = Payload> {
    steps: AsyncSteps<P>,
}

impl<P: PipelineData + Send + Sync + 'static> Default for PipelineBuilder<P> {
    fn default() -> Self {
        PipelineBuilder::new()
    }
}

// cup: allow-plain a part of a primitive itself: it builds a Pipeline
impl<P: PipelineData + Send + Sync + 'static> PipelineBuilder<P> {
    pub fn new() -> Self {
        PipelineBuilder { steps: Vec::new() }
    }

    pub fn filter<F: Filter<P> + Send + Sync + 'static>(mut self, filter: F) -> Self {
        self.steps.push(Box::new(FilterStep(filter)));
        self
    }

    pub fn valve<Q, F>(mut self, predicate: Q, filter: F) -> Self
    where
        Q: Predicate<P> + Send + Sync + 'static,
        F: Filter<P> + Send + Sync + 'static,
    {
        self.steps.push(Box::new(ValveStep(predicate, filter)));
        self
    }

    pub fn tap<T: Tap<P> + Send + Sync + 'static>(mut self, tap: T) -> Self {
        self.steps.push(Box::new(TapStep(tap)));
        self
    }

    /// The steps so far, as the steps of an `AsyncPipeline`.
    fn promote(self) -> AsyncPipelineBuilder<P> {
        let steps = self
            .steps
            .into_iter()
            .map(|step| Box::new(move |p: &mut AsyncPipeline<P>| step.add_async(p)) as _)
            .collect();
        AsyncPipelineBuilder { steps }
    }

    pub fn async_filter<F: AsyncFilter<P> + 'static>(self, filter: F) -> AsyncPipelineBuilder<P> {
        self.promote().async_filter(filter)
    }

    pub fn async_tap<T: AsyncTap<P> + 'static>(self, tap: T) -> AsyncPipelineBuilder<P> {
        self.promote().async_tap(tap)
    }

    pub fn build(self) -> Pipeline<P> {
        let mut pipeline = Pipeline::new();
        for step in self.steps {
            step.add_sync(&mut pipeline);
        }
        pipeline
    }
}

// cup: allow-plain a part of a primitive itself: it builds an AsyncPipeline
impl<P: PipelineData + Send + Sync + 'static> AsyncPipelineBuilder<P> {
    pub fn filter<F: Filter<P> + Send + Sync + 'static>(mut self, filter: F) -> Self {
        self.steps.push(Box::new(move |p| p.add_filter(filter)));
        self
    }

    pub fn valve<Q, F>(mut self, predicate: Q, filter: F) -> Self
    where
        Q: Predicate<P> + Send + Sync + 'static,
        F: Filter<P> + Send + Sync + 'static,
    {
        self.steps
            .push(Box::new(move |p| p.add_valve(predicate, filter)));
        self
    }

    pub fn tap<T: Tap<P> + Send + Sync + 'static>(mut self, tap: T) -> Self {
        self.steps.push(Box::new(move |p| p.add_tap(tap)));
        self
    }

    pub fn async_filter<F: AsyncFilter<P> + 'static>(mut self, filter: F) -> Self {
        self.steps
            .push(Box::new(move |p| p.add_async_filter(filter)));
        self
    }

    pub fn async_tap<T: AsyncTap<P> + 'static>(mut self, tap: T) -> Self {
        self.steps.push(Box::new(move |p| p.add_async_tap(tap)));
        self
    }

    pub fn build(self) -> AsyncPipeline<P> {
        let mut pipeline = AsyncPipeline::new();
        for add in self.steps {
            add(&mut pipeline);
        }
        pipeline
    }
}
