// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
//! Written by codeupipe-compile from SignupPipeline. Do not edit it: compile again.
//!
//! Plain Rust, with no codeupipe: a struct with one field for each key that
//! the steps use, and one function for each step. An Observer can watch a
//! run. A Tap failure does not stop the run.
/// The error of a step.
pub type StepError = Box<dyn std::error::Error + Send + Sync>;
/// The data of SignupPipeline: one field for each key that its steps use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignupData {
    /// The key "email".
    pub email: Option<String>,
    /// The key "welcome".
    pub welcome: Option<bool>,
    /// The key "message".
    pub message: Option<String>,
    /// The key "coupon".
    pub coupon: Option<String>,
    /// The key "discount".
    pub discount: Option<f64>,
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
/// The data while the steps of SignupPipeline run. Text that no step has
/// written yet is the caller's, borrowed and not copied.
#[derive(Clone)]
pub struct SignupWork<'a> {
    pub email: Option<::std::borrow::Cow<'a, str>>,
    pub welcome: Option<bool>,
    pub message: Option<::std::borrow::Cow<'a, str>>,
    pub coupon: Option<::std::borrow::Cow<'a, str>>,
    pub discount: Option<f64>,
}
/// The setting `text` of WelcomeFilter, made once and not at each run.
fn cup_02_welcome_filter_text() -> &'static String {
    static VALUE: ::std::sync::OnceLock<String> = ::std::sync::OnceLock::new();
    VALUE.get_or_init(|| String::from("Welcome"))
}
/// NormalizeEmailFilter
fn cup_01_normalize_email_filter(payload: &mut SignupWork<'_>) -> Result<(), StepError> {
    let email = payload.email.as_deref().unwrap_or("").trim().to_lowercase();
    if email.is_empty() {
        return Err("there is no email".into());
    }
    payload.email = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        email,
    )));
    Ok(())
}
/// WelcomeFilter
fn cup_02_welcome_filter(payload: &mut SignupWork<'_>) -> Result<(), StepError> {
    payload.welcome = Some(::core::convert::Into::into(true));
    payload.message = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        format!("{}!", (*cup_02_welcome_filter_text())),
    )));
    Ok(())
}
/// HasKeyPredicate
fn cup_03_when_has_key_predicate(payload: &SignupWork<'_>) -> bool {
    payload.coupon.is_some()
}
/// ApplyCouponFilter
fn cup_03_apply_coupon_filter(payload: &mut SignupWork<'_>) -> Result<(), StepError> {
    payload.coupon = None;
    payload.discount = Some(::core::convert::Into::into(5.0));
    Ok(())
}
/// CountTap
fn cup_04_count_tap(payload: &SignupWork<'_>) -> Result<(), StepError> {
    std::hint::black_box(payload.welcome);
    Ok(())
}
/// Runs the steps of SignupPipeline, in order. The caller's text is read where
/// it is: only the text that no step wrote is copied into the output.
pub fn run(input: &SignupData) -> Result<SignupData, StepError> {
    run_observed(input, &mut ())
}
/// `run`, telling `observer` what happens.
pub fn run_observed<O: for<'a> Observer<SignupWork<'a>>>(
    input: &SignupData,
    observer: &mut O,
) -> Result<SignupData, StepError> {
    let mut payload = SignupWork {
        email: input.email.as_deref().map(::std::borrow::Cow::Borrowed),
        welcome: input.welcome,
        message: input.message.as_deref().map(::std::borrow::Cow::Borrowed),
        coupon: input.coupon.as_deref().map(::std::borrow::Cow::Borrowed),
        discount: input.discount,
    };
    observer.before(None, &payload);
    observer.before(Some("NormalizeEmailFilter"), &payload);
    match cup_01_normalize_email_filter(&mut payload) {
        Ok(()) => observer.executed("NormalizeEmailFilter"),
        Err(error) => {
            return Err(failed(observer, "NormalizeEmailFilter", error, &payload));
        }
    }
    observer.after(Some("NormalizeEmailFilter"), &payload);
    observer.before(Some("WelcomeFilter"), &payload);
    match cup_02_welcome_filter(&mut payload) {
        Ok(()) => observer.executed("WelcomeFilter"),
        Err(error) => return Err(failed(observer, "WelcomeFilter", error, &payload)),
    }
    observer.after(Some("WelcomeFilter"), &payload);
    observer.before(Some("ApplyCouponFilter"), &payload);
    if cup_03_when_has_key_predicate(&payload) {
        match cup_03_apply_coupon_filter(&mut payload) {
            Ok(()) => observer.executed("ApplyCouponFilter"),
            Err(error) => {
                return Err(failed(observer, "ApplyCouponFilter", error, &payload));
            }
        }
    } else {
        observer.skipped("ApplyCouponFilter");
    }
    observer.after(Some("ApplyCouponFilter"), &payload);
    if let Err(error) = cup_04_count_tap(&payload) {
        observer.tap_error("CountTap", error);
    }
    observer.executed("CountTap");
    observer.after(None, &payload);
    Ok(SignupData {
        email: payload.email.map(::std::borrow::Cow::into_owned),
        welcome: payload.welcome,
        message: payload.message.map(::std::borrow::Cow::into_owned),
        coupon: payload.coupon.map(::std::borrow::Cow::into_owned),
        discount: payload.discount,
    })
}
