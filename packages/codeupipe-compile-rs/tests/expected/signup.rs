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
    pub coupon: Option<Value>,
    /// The key "discount".
    pub discount: Option<f64>,
}
/// A value of any shape, as JSON has.
#[allow(dead_code)]
#[derive(Clone, Default, PartialEq)]
pub enum Value {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    List(Vec<Value>),
    Map(Map),
}
/// A map that keeps the order of its keys.
#[allow(dead_code)]
#[derive(Clone, Default, PartialEq)]
pub struct Map {
    entries: Vec<(String, Value)>,
}
#[allow(dead_code)]
impl Map {
    pub fn new() -> Self {
        Map::default()
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
    pub fn insert(&mut self, key: impl AsRef<str>, value: impl Into<Value>) {
        let key = key.as_ref();
        match self.entries.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = value.into(),
            None => self.entries.push((key.to_string(), value.into())),
        }
    }
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(k, _)| k.as_str())
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }
}
impl<K: AsRef<str>, V: Into<Value>, const N: usize> From<[(K, V); N]> for Map {
    fn from(pairs: [(K, V); N]) -> Self {
        let mut map = Map::new();
        for (key, value) in pairs {
            map.insert(key, value);
        }
        map
    }
}
#[allow(dead_code)]
impl Value {
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Number(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_list(&self) -> Option<&[Value]> {
        match self {
            Value::List(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_map(&self) -> Option<&Map> {
        match self {
            Value::Map(v) => Some(v),
            _ => None,
        }
    }
}
/// Printed as JSON is, as codeupipe prints it.
impl std::fmt::Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Null => f.write_str("null"),
            Value::Bool(value) => write!(f, "{value}"),
            Value::Number(value) if value.fract() == 0.0 && value.abs() < 1e15 => {
                write!(f, "{}", *value as i64)
            }
            Value::Number(value) => write!(f, "{value}"),
            Value::String(value) => write!(f, "{value:?}"),
            Value::List(values) => f.debug_list().entries(values).finish(),
            Value::Map(map) => write!(f, "{map:?}"),
        }
    }
}
impl std::fmt::Debug for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}
impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::Bool(v)
    }
}
impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value::Number(v)
    }
}
impl From<f32> for Value {
    fn from(v: f32) -> Self {
        Value::Number(v.into())
    }
}
impl From<i8> for Value {
    fn from(v: i8) -> Self {
        Value::Number(v.into())
    }
}
impl From<i16> for Value {
    fn from(v: i16) -> Self {
        Value::Number(v.into())
    }
}
impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Value::Number(v.into())
    }
}
impl From<u8> for Value {
    fn from(v: u8) -> Self {
        Value::Number(v.into())
    }
}
impl From<u16> for Value {
    fn from(v: u16) -> Self {
        Value::Number(v.into())
    }
}
impl From<u32> for Value {
    fn from(v: u32) -> Self {
        Value::Number(v.into())
    }
}
impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Value::Number(v as f64)
    }
}
impl From<isize> for Value {
    fn from(v: isize) -> Self {
        Value::Number(v as f64)
    }
}
impl From<u64> for Value {
    fn from(v: u64) -> Self {
        Value::Number(v as f64)
    }
}
impl From<usize> for Value {
    fn from(v: usize) -> Self {
        Value::Number(v as f64)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::String(v.to_string())
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Value::String(v)
    }
}
impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Self {
        Value::List(v)
    }
}
impl From<Map> for Value {
    fn from(v: Map) -> Self {
        Value::Map(v)
    }
}
impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Self {
        v.map_or(Value::Null, Into::into)
    }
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
/// The data while the steps of SignupPipeline run. Text that no step has
/// written yet is the caller's, borrowed and not copied.
#[derive(Clone)]
pub struct SignupWork<'a> {
    pub email: Option<::std::borrow::Cow<'a, str>>,
    pub welcome: Option<bool>,
    pub message: Option<::std::borrow::Cow<'a, str>>,
    pub coupon: Option<::std::borrow::Cow<'a, Value>>,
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
        coupon: input.coupon.as_ref().map(::std::borrow::Cow::Borrowed),
        discount: input.discount,
    };
    observer.before(None, &payload);
    let started = start::<SignupWork<'_>, O>(observer);
    observer.before(Some("NormalizeEmailFilter"), &payload);
    match cup_01_normalize_email_filter(&mut payload) {
        Ok(()) => observer.executed("NormalizeEmailFilter"),
        Err(error) => {
            took(observer, "NormalizeEmailFilter", started);
            return Err(failed(observer, "NormalizeEmailFilter", error, &payload));
        }
    }
    observer.after(Some("NormalizeEmailFilter"), &payload);
    took(observer, "NormalizeEmailFilter", started);
    let started = start::<SignupWork<'_>, O>(observer);
    observer.before(Some("WelcomeFilter"), &payload);
    match cup_02_welcome_filter(&mut payload) {
        Ok(()) => observer.executed("WelcomeFilter"),
        Err(error) => {
            took(observer, "WelcomeFilter", started);
            return Err(failed(observer, "WelcomeFilter", error, &payload));
        }
    }
    observer.after(Some("WelcomeFilter"), &payload);
    took(observer, "WelcomeFilter", started);
    let started = start::<SignupWork<'_>, O>(observer);
    observer.before(Some("ApplyCouponFilter"), &payload);
    if cup_03_when_has_key_predicate(&payload) {
        match cup_03_apply_coupon_filter(&mut payload) {
            Ok(()) => observer.executed("ApplyCouponFilter"),
            Err(error) => {
                took(observer, "ApplyCouponFilter", started);
                return Err(failed(observer, "ApplyCouponFilter", error, &payload));
            }
        }
    } else {
        observer.skipped("ApplyCouponFilter");
    }
    observer.after(Some("ApplyCouponFilter"), &payload);
    took(observer, "ApplyCouponFilter", started);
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
