// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
//! Written by codeupipe-compile from GreetPipeline. Do not edit it: compile again.
//!
//! Plain Rust, with no codeupipe: a struct with one field for each key that
//! the steps use, and one function for each step. An Observer can watch a
//! run. A Tap failure does not stop the run.
/// The error of a step.
pub type StepError = Box<dyn std::error::Error + Send + Sync>;
/// The data of GreetPipeline: one field for each key that its steps use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreetData {
    /// The key "name".
    pub name: Option<String>,
    /// The key "vip".
    pub vip: Option<String>,
    /// The key "note".
    pub note: Option<String>,
    /// The key "badge".
    pub badge: Option<String>,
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
}
impl<D> Observer<D> for () {
    const READS_DATA: bool = false;
}
/// What happened in one run.
#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct RunState {
    pub executed: Vec<&'static str>,
    pub skipped: Vec<&'static str>,
    pub errors: Vec<(&'static str, StepError)>,
}
impl<D> Observer<D> for RunState {
    const READS_DATA: bool = false;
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
/// The data while the steps of GreetPipeline run. Text that no step has
/// written yet is the caller's, borrowed and not copied.
#[derive(Clone)]
pub struct GreetWork<'a> {
    pub name: Option<::std::borrow::Cow<'a, str>>,
    pub vip: Option<::std::borrow::Cow<'a, str>>,
    pub note: Option<::std::borrow::Cow<'a, str>>,
    pub badge: Option<::std::borrow::Cow<'a, str>>,
}
/// TrimNameFilter
fn cup_01_trim_name_filter(payload: &mut GreetWork<'_>) -> Result<(), StepError> {
    let name = payload.name.as_deref().unwrap_or("").trim().to_string();
    payload.name = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(name)));
    Ok(())
}
/// VipPredicate
fn cup_02_when_vip_predicate(payload: &GreetWork<'_>) -> bool {
    payload.vip.is_some()
}
/// NoteFilter
fn cup_02_note_filter(payload: &mut GreetWork<'_>) -> Result<(), StepError> {
    let name = payload.name.as_deref().unwrap_or("");
    payload.note = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        format!("VIP guest {name}"),
    )));
    payload.badge = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        "gold",
    )));
    Ok(())
}
/// Runs the steps of GreetPipeline, in order. The caller's text is read where
/// it is: only the text that no step wrote is copied into the output.
pub fn run(input: &GreetData) -> Result<GreetData, StepError> {
    run_observed(input, &mut ())
}
/// `run`, telling `observer` what happens.
pub fn run_observed<O: for<'a> Observer<GreetWork<'a>>>(
    input: &GreetData,
    observer: &mut O,
) -> Result<GreetData, StepError> {
    let mut payload = GreetWork {
        name: input.name.as_deref().map(::std::borrow::Cow::Borrowed),
        vip: input.vip.as_deref().map(::std::borrow::Cow::Borrowed),
        note: input.note.as_deref().map(::std::borrow::Cow::Borrowed),
        badge: input.badge.as_deref().map(::std::borrow::Cow::Borrowed),
    };
    observer.before(None, &payload);
    observer.before(Some("TrimNameFilter"), &payload);
    match cup_01_trim_name_filter(&mut payload) {
        Ok(()) => observer.executed("TrimNameFilter"),
        Err(error) => return Err(failed(observer, "TrimNameFilter", error, &payload)),
    }
    observer.after(Some("TrimNameFilter"), &payload);
    observer.before(Some("NoteFilter"), &payload);
    if cup_02_when_vip_predicate(&payload) {
        match cup_02_note_filter(&mut payload) {
            Ok(()) => observer.executed("NoteFilter"),
            Err(error) => return Err(failed(observer, "NoteFilter", error, &payload)),
        }
    } else {
        observer.skipped("NoteFilter");
    }
    observer.after(Some("NoteFilter"), &payload);
    observer.after(None, &payload);
    Ok(GreetData {
        name: payload.name.map(::std::borrow::Cow::into_owned),
        vip: payload.vip.map(::std::borrow::Cow::into_owned),
        note: payload.note.map(::std::borrow::Cow::into_owned),
        badge: payload.badge.map(::std::borrow::Cow::into_owned),
    })
}
