//! Written by codeupipe-compile from AsyncContractPipeline. Do not edit it: compile again.
//!
//! Plain Rust, with no codeupipe: a struct with one field for each key that
//! the steps use, and one function for each step. An Observer can watch a
//! run. A Tap failure does not stop the run.
/// The error of a step.
pub type StepError = Box<dyn std::error::Error + Send + Sync>;
/// The data of AsyncContractPipeline: one field for each key that its steps use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AsyncContractData {
    /// The key "n".
    pub n: Option<f64>,
}
/// The future of an AsyncObserver method. It is `Send`, so that a run is too.
pub type ObserverFuture<'a> = ::std::pin::Pin<
    Box<dyn ::std::future::Future<Output = ()> + Send + 'a>,
>;
/// Watches an async run: the Hooks of compiled code, which wait. Implement what you need.
/// `()` watches nothing and costs nothing. An observer is `Send` and `Sync`, as an AsyncHook is.
#[allow(dead_code)]
pub trait AsyncObserver<D>: Send + Sync {
    /// `false` when the data is not read, so that no copy is made for it.
    const READS_DATA: bool = true;
    /// Before a step, or before the run (`step` is `None`).
    fn before<'a>(
        &'a mut self,
        _step: Option<&'static str>,
        _data: &'a D,
    ) -> ObserverFuture<'a> {
        Box::pin(async {})
    }
    /// After a step, or after the run (`step` is `None`).
    fn after<'a>(
        &'a mut self,
        _step: Option<&'static str>,
        _data: &'a D,
    ) -> ObserverFuture<'a> {
        Box::pin(async {})
    }
    /// A step failed: told for the step, then for the run (`step` is `None`).
    fn on_error<'a>(
        &'a mut self,
        _step: Option<&'static str>,
        _error: &'a StepError,
        _data: &'a D,
    ) -> ObserverFuture<'a> {
        Box::pin(async {})
    }
    /// A step ran.
    fn executed(&mut self, _step: &'static str) {}
    /// A Valve did not run its Filter.
    fn skipped(&mut self, _step: &'static str) {}
    /// A Tap failed. The run goes on.
    fn tap_error(&mut self, _step: &'static str, _error: StepError) {}
    /// `true` to time each step. No clock is read when it is `false`.
    fn timing(&self) -> bool {
        false
    }
    /// How long a step took, when `timing` is `true`. A Tap is not timed.
    fn timed(&mut self, _step: &'static str, _time: ::std::time::Duration) {}
}
impl<D> AsyncObserver<D> for () {
    const READS_DATA: bool = false;
}
/// What happened in one run. It is emptied when a run starts.
#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct RunState {
    pub executed: Vec<&'static str>,
    pub skipped: Vec<&'static str>,
    pub errors: Vec<(&'static str, StepError)>,
    /// Set it to time each step.
    pub timing: bool,
    /// The time of each step, in order, when `timing` is set.
    pub timings: Vec<(&'static str, ::std::time::Duration)>,
    /// The caller's name for the run. A run does not change it.
    pub trace_id: Option<String>,
}
#[allow(dead_code)]
impl<D> AsyncObserver<D> for RunState {
    const READS_DATA: bool = false;
    fn before<'a>(
        &'a mut self,
        step: Option<&'static str>,
        _data: &'a D,
    ) -> ObserverFuture<'a> {
        Box::pin(async move {
            if step.is_none() {
                self.executed.clear();
                self.skipped.clear();
                self.errors.clear();
                self.timings.clear();
            }
        })
    }
    fn timing(&self) -> bool {
        self.timing
    }
    fn timed(&mut self, step: &'static str, time: ::std::time::Duration) {
        self.timings.push((step, time));
    }
    fn executed(&mut self, step: &'static str) {
        self.executed.push(step);
    }
    fn skipped(&mut self, step: &'static str) {
        self.skipped.push(step);
    }
    fn tap_error(&mut self, step: &'static str, error: StepError) {
        self.errors.push((step, error));
    }
}
/// Two observers of one run, such as a RunState and your own.
impl<D: Sync, A: AsyncObserver<D>, B: AsyncObserver<D>> AsyncObserver<D> for (A, B) {
    const READS_DATA: bool = A::READS_DATA || B::READS_DATA;
    fn before<'a>(
        &'a mut self,
        step: Option<&'static str>,
        data: &'a D,
    ) -> ObserverFuture<'a> {
        Box::pin(async move {
            self.0.before(step, data).await;
            self.1.before(step, data).await;
        })
    }
    fn after<'a>(
        &'a mut self,
        step: Option<&'static str>,
        data: &'a D,
    ) -> ObserverFuture<'a> {
        Box::pin(async move {
            self.0.after(step, data).await;
            self.1.after(step, data).await;
        })
    }
    fn on_error<'a>(
        &'a mut self,
        step: Option<&'static str>,
        error: &'a StepError,
        data: &'a D,
    ) -> ObserverFuture<'a> {
        Box::pin(async move {
            self.0.on_error(step, error, data).await;
            self.1.on_error(step, error, data).await;
        })
    }
    fn executed(&mut self, step: &'static str) {
        AsyncObserver::<D>::executed(&mut self.0, step);
        AsyncObserver::<D>::executed(&mut self.1, step);
    }
    fn skipped(&mut self, step: &'static str) {
        AsyncObserver::<D>::skipped(&mut self.0, step);
        AsyncObserver::<D>::skipped(&mut self.1, step);
    }
    fn tap_error(&mut self, step: &'static str, error: StepError) {
        let text = error.to_string();
        AsyncObserver::<D>::tap_error(&mut self.0, step, error);
        AsyncObserver::<D>::tap_error(&mut self.1, step, text.into());
    }
    fn timing(&self) -> bool {
        self.0.timing() || self.1.timing()
    }
    fn timed(&mut self, step: &'static str, time: ::std::time::Duration) {
        self.0.timed(step, time);
        self.1.timed(step, time);
    }
}
fn start<D, O: AsyncObserver<D>>(observer: &O) -> Option<::std::time::Instant> {
    observer.timing().then(::std::time::Instant::now)
}
fn took<D>(
    observer: &mut impl AsyncObserver<D>,
    step: &'static str,
    started: Option<::std::time::Instant>,
) {
    if let Some(started) = started {
        observer.timed(step, started.elapsed());
    }
}
async fn failed<D, O: AsyncObserver<D>>(
    observer: &mut O,
    step: &'static str,
    error: StepError,
    data: &D,
) -> StepError {
    observer.on_error(Some(step), &error, data).await;
    observer.on_error(None, &error, data).await;
    error
}
/// A condition of a step contract was false:
/// `error.downcast_ref::<StepContractError>()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepContractError {
    /// The label of the step, or of the pipeline.
    pub step: &'static str,
    /// `requires` or `ensures`.
    pub side: &'static str,
    pub condition: &'static str,
}
impl std::fmt::Display for StepContractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} {}", self.step, self.side, self.condition)
    }
}
impl std::error::Error for StepContractError {}
#[cold]
fn unmet(step: &'static str, side: &'static str, condition: &'static str) -> StepError {
    Box::new(StepContractError {
        step,
        side,
        condition,
    })
}
/// CheckedAsync
async fn cup_01_checked_async(payload: &mut AsyncContractData) -> Result<(), StepError> {
    payload.n = Some(::core::convert::Into::into(5.0));
    Ok(())
}
/// KeyPredicate(n)
fn cup_01_requires_1_key_predicate(payload: &AsyncContractData) -> bool {
    payload.n.is_some()
}
/// CheckedAsync, with its step contract
async fn cup_01_checked_async_checked(
    payload: &mut AsyncContractData,
) -> Result<(), StepError> {
    if !cup_01_requires_1_key_predicate(payload) {
        return Err(unmet("CheckedAsync", "requires", "KeyPredicate(n)"));
    }
    cup_01_checked_async(payload).await
}
/// Runs the steps of AsyncContractPipeline, in order, on a copy of `input`.
pub async fn run_async(
    input: &AsyncContractData,
) -> Result<AsyncContractData, StepError> {
    run_observed_async(input, &mut ()).await
}
/// `run_async`, telling `observer` what happens.
pub async fn run_observed_async<O: AsyncObserver<AsyncContractData>>(
    input: &AsyncContractData,
    observer: &mut O,
) -> Result<AsyncContractData, StepError> {
    let mut payload = input.clone();
    observer.before(None, &payload).await;
    let started = start::<AsyncContractData, O>(observer);
    observer.before(Some("CheckedAsync"), &payload).await;
    match cup_01_checked_async_checked(&mut payload).await {
        Ok(()) => observer.executed("CheckedAsync"),
        Err(error) => {
            took(observer, "CheckedAsync", started);
            return Err(failed(observer, "CheckedAsync", error, &payload).await);
        }
    }
    observer.after(Some("CheckedAsync"), &payload).await;
    took(observer, "CheckedAsync", started);
    observer.after(None, &payload).await;
    Ok(payload)
}
