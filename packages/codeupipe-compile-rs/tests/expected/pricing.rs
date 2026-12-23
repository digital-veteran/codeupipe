// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
//! Written by codeupipe-compile from PricingPipeline. Do not edit it: compile again.
//!
//! Plain Rust, with no codeupipe: a struct with one field for each key that
//! the steps use, and one function for each step. An Observer can watch a
//! run. A Tap failure does not stop the run.
/// The error of a step.
pub type StepError = Box<dyn std::error::Error + Send + Sync>;
/// The data of PricingPipeline: one field for each key that its steps use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PricingData {
    /// The key "price".
    pub price: Option<f64>,
    /// The key "qty".
    pub qty: Option<f64>,
    /// The key "bulk".
    pub bulk: Option<bool>,
}
/// Watches a run: the Hooks of compiled code. Implement what you need. `()`
/// watches nothing and costs nothing.
#[allow(dead_code)]
pub trait Observer<D> {
    /// `false` when the data is not read, so that no copy is made for it.
    const READS_DATA: bool = true;
    /// Before a step, or before the run (`step` is `None`).
    fn before(&mut self, _step: Option<&'static str>, _data: &D) {}
    /// After a step, or after the run (`step` is `None`).
    fn after(&mut self, _step: Option<&'static str>, _data: &D) {}
    /// A step failed: told for the step, then for the run (`step` is `None`).
    fn on_error(&mut self, _step: Option<&'static str>, _error: &StepError, _data: &D) {}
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
impl<D> Observer<D> for () {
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
impl<D> Observer<D> for RunState {
    const READS_DATA: bool = false;
    fn before(&mut self, step: Option<&'static str>, _data: &D) {
        if step.is_none() {
            self.executed.clear();
            self.skipped.clear();
            self.errors.clear();
            self.timings.clear();
        }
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
impl<D, A: Observer<D>, B: Observer<D>> Observer<D> for (A, B) {
    const READS_DATA: bool = A::READS_DATA || B::READS_DATA;
    fn before(&mut self, step: Option<&'static str>, data: &D) {
        self.0.before(step, data);
        self.1.before(step, data);
    }
    fn after(&mut self, step: Option<&'static str>, data: &D) {
        self.0.after(step, data);
        self.1.after(step, data);
    }
    fn on_error(&mut self, step: Option<&'static str>, error: &StepError, data: &D) {
        self.0.on_error(step, error, data);
        self.1.on_error(step, error, data);
    }
    fn executed(&mut self, step: &'static str) {
        Observer::<D>::executed(&mut self.0, step);
        Observer::<D>::executed(&mut self.1, step);
    }
    fn skipped(&mut self, step: &'static str) {
        Observer::<D>::skipped(&mut self.0, step);
        Observer::<D>::skipped(&mut self.1, step);
    }
    fn tap_error(&mut self, step: &'static str, error: StepError) {
        let text = error.to_string();
        Observer::<D>::tap_error(&mut self.0, step, error);
        Observer::<D>::tap_error(&mut self.1, step, text.into());
    }
    fn timing(&self) -> bool {
        self.0.timing() || self.1.timing()
    }
    fn timed(&mut self, step: &'static str, time: ::std::time::Duration) {
        self.0.timed(step, time);
        self.1.timed(step, time);
    }
}
fn start<D, O: Observer<D>>(observer: &O) -> Option<::std::time::Instant> {
    observer.timing().then(::std::time::Instant::now)
}
fn took<D>(
    observer: &mut impl Observer<D>,
    step: &'static str,
    started: Option<::std::time::Instant>,
) {
    if let Some(started) = started {
        observer.timed(step, started.elapsed());
    }
}
fn failed<D, O: Observer<D>>(
    observer: &mut O,
    step: &'static str,
    error: StepError,
    data: &D,
) -> StepError {
    observer.on_error(Some(step), &error, data);
    observer.on_error(None, &error, data);
    error
}
/// DiscountFilter
fn cup_01_discount_filter(payload: &mut PricingData) -> Result<(), StepError> {
    let price = payload.price.unwrap_or(0.0) * (1.0 - 0.1);
    payload.price = Some(::core::convert::Into::into((price * 100.0).round() / 100.0));
    Ok(())
}
/// AtLeastPredicate
fn cup_02_when_at_least_predicate(payload: &PricingData) -> bool {
    payload.qty.unwrap_or(0.0) >= 10.0
}
/// MarkBulkFilter
fn cup_02_mark_bulk_filter(payload: &mut PricingData) -> Result<(), StepError> {
    payload.bulk = Some(::core::convert::Into::into(true));
    Ok(())
}
/// AuditTap
fn cup_03_audit_tap(payload: &PricingData) -> Result<(), StepError> {
    if payload.price.unwrap_or(0.0) < 0.0 {
        return Err("the price is below zero".into());
    }
    Ok(())
}
/// Runs the steps of PricingPipeline, in order, on a copy of `input`.
pub fn run(input: &PricingData) -> Result<PricingData, StepError> {
    run_observed(input, &mut ())
}
/// `run`, telling `observer` what happens.
pub fn run_observed<O: Observer<PricingData>>(
    input: &PricingData,
    observer: &mut O,
) -> Result<PricingData, StepError> {
    let mut payload = input.clone();
    observer.before(None, &payload);
    let started = start::<PricingData, O>(observer);
    observer.before(Some("DiscountFilter"), &payload);
    match cup_01_discount_filter(&mut payload) {
        Ok(()) => observer.executed("DiscountFilter"),
        Err(error) => {
            took(observer, "DiscountFilter", started);
            return Err(failed(observer, "DiscountFilter", error, &payload));
        }
    }
    observer.after(Some("DiscountFilter"), &payload);
    took(observer, "DiscountFilter", started);
    let started = start::<PricingData, O>(observer);
    observer.before(Some("MarkBulkFilter"), &payload);
    if cup_02_when_at_least_predicate(&payload) {
        match cup_02_mark_bulk_filter(&mut payload) {
            Ok(()) => observer.executed("MarkBulkFilter"),
            Err(error) => {
                took(observer, "MarkBulkFilter", started);
                return Err(failed(observer, "MarkBulkFilter", error, &payload));
            }
        }
    } else {
        observer.skipped("MarkBulkFilter");
    }
    observer.after(Some("MarkBulkFilter"), &payload);
    took(observer, "MarkBulkFilter", started);
    if let Err(error) = cup_03_audit_tap(&payload) {
        observer.tap_error("AuditTap", error);
    }
    observer.executed("AuditTap");
    observer.after(None, &payload);
    Ok(payload)
}
