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
    pub vip: Option<Value>,
    /// The key "note".
    pub note: Option<String>,
    /// The key "badge".
    pub badge: Option<String>,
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
/// The data while the steps of GreetPipeline run. Text that no step has
/// written yet is the caller's, borrowed and not copied.
#[derive(Clone)]
pub struct GreetWork<'a> {
    pub name: Option<::std::borrow::Cow<'a, str>>,
    pub vip: Option<::std::borrow::Cow<'a, Value>>,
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
        vip: input.vip.as_ref().map(::std::borrow::Cow::Borrowed),
        note: input.note.as_deref().map(::std::borrow::Cow::Borrowed),
        badge: input.badge.as_deref().map(::std::borrow::Cow::Borrowed),
    };
    observer.before(None, &payload);
    let started = start::<GreetWork<'_>, O>(observer);
    observer.before(Some("TrimNameFilter"), &payload);
    match cup_01_trim_name_filter(&mut payload) {
        Ok(()) => observer.executed("TrimNameFilter"),
        Err(error) => {
            took(observer, "TrimNameFilter", started);
            return Err(failed(observer, "TrimNameFilter", error, &payload));
        }
    }
    observer.after(Some("TrimNameFilter"), &payload);
    took(observer, "TrimNameFilter", started);
    let started = start::<GreetWork<'_>, O>(observer);
    observer.before(Some("NoteFilter"), &payload);
    if cup_02_when_vip_predicate(&payload) {
        match cup_02_note_filter(&mut payload) {
            Ok(()) => observer.executed("NoteFilter"),
            Err(error) => {
                took(observer, "NoteFilter", started);
                return Err(failed(observer, "NoteFilter", error, &payload));
            }
        }
    } else {
        observer.skipped("NoteFilter");
    }
    observer.after(Some("NoteFilter"), &payload);
    took(observer, "NoteFilter", started);
    observer.after(None, &payload);
    Ok(GreetData {
        name: payload.name.map(::std::borrow::Cow::into_owned),
        vip: payload.vip.map(::std::borrow::Cow::into_owned),
        note: payload.note.map(::std::borrow::Cow::into_owned),
        badge: payload.badge.map(::std::borrow::Cow::into_owned),
    })
}
