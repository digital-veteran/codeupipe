// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
//! Written by codeupipe-compile from CopiesPipeline. Do not edit it: compile again.
//!
//! Plain Rust, with no codeupipe: a struct with one field for each key that
//! the steps use, and one function for each step. An Observer can watch a
//! run. A Tap failure does not stop the run.
/// The error of a step.
pub type StepError = Box<dyn std::error::Error + Send + Sync>;
/// The data of CopiesPipeline: one field for each key that its steps use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CopiesData {
    /// The key "number".
    pub number: Option<f64>,
    /// The key "whole_number_as_number".
    pub whole_number_as_number: Option<Value>,
    /// The key "whole_number_as_flag".
    pub whole_number_as_flag: Option<Value>,
    /// The key "whole_number_as_text".
    pub whole_number_as_text: Option<Value>,
    /// The key "flag".
    pub flag: Option<bool>,
    /// The key "whole_flag_as_number".
    pub whole_flag_as_number: Option<Value>,
    /// The key "whole_flag_as_flag".
    pub whole_flag_as_flag: Option<Value>,
    /// The key "whole_flag_as_text".
    pub whole_flag_as_text: Option<Value>,
    /// The key "text".
    pub text: Option<String>,
    /// The key "whole_text_as_number".
    pub whole_text_as_number: Option<Value>,
    /// The key "whole_text_as_flag".
    pub whole_text_as_flag: Option<Value>,
    /// The key "whole_text_as_text".
    pub whole_text_as_text: Option<Value>,
    /// The key "typed_number_as_number".
    pub typed_number_as_number: Option<f64>,
    /// The key "typed_number_as_flag".
    pub typed_number_as_flag: Option<Value>,
    /// The key "typed_number_as_text".
    pub typed_number_as_text: Option<Value>,
    /// The key "typed_flag_as_number".
    pub typed_flag_as_number: Option<Value>,
    /// The key "typed_flag_as_flag".
    pub typed_flag_as_flag: Option<bool>,
    /// The key "typed_flag_as_text".
    pub typed_flag_as_text: Option<Value>,
    /// The key "typed_text_as_number".
    pub typed_text_as_number: Option<Value>,
    /// The key "typed_text_as_flag".
    pub typed_text_as_flag: Option<Value>,
    /// The key "typed_text_as_text".
    pub typed_text_as_text: Option<String>,
    /// The key "saw_whole".
    pub saw_whole: Option<String>,
    /// The key "saw_typed".
    pub saw_typed: Option<String>,
    /// The key "scaled".
    pub scaled: Option<f64>,
    /// The key "stepped".
    pub stepped: Option<f64>,
    /// The key "picked".
    pub picked: Option<f64>,
    /// The key "above".
    pub above: Option<bool>,
    /// The key "size".
    pub size: Option<Value>,
    /// The key "count".
    pub count: Option<Value>,
    /// The key "small".
    pub small: Option<f64>,
    /// The key "maybe".
    pub maybe: Option<Value>,
    /// The key "greeting".
    pub greeting: Option<String>,
    /// The key "saw_computed".
    pub saw_computed: Option<String>,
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
/// The data while the steps of CopiesPipeline run. Text that no step has
/// written yet is the caller's, borrowed and not copied.
#[derive(Clone)]
pub struct CopiesWork<'a> {
    pub number: Option<f64>,
    pub whole_number_as_number: Option<::std::borrow::Cow<'a, Value>>,
    pub whole_number_as_flag: Option<::std::borrow::Cow<'a, Value>>,
    pub whole_number_as_text: Option<::std::borrow::Cow<'a, Value>>,
    pub flag: Option<bool>,
    pub whole_flag_as_number: Option<::std::borrow::Cow<'a, Value>>,
    pub whole_flag_as_flag: Option<::std::borrow::Cow<'a, Value>>,
    pub whole_flag_as_text: Option<::std::borrow::Cow<'a, Value>>,
    pub text: Option<::std::borrow::Cow<'a, str>>,
    pub whole_text_as_number: Option<::std::borrow::Cow<'a, Value>>,
    pub whole_text_as_flag: Option<::std::borrow::Cow<'a, Value>>,
    pub whole_text_as_text: Option<::std::borrow::Cow<'a, Value>>,
    pub typed_number_as_number: Option<f64>,
    pub typed_number_as_flag: Option<::std::borrow::Cow<'a, Value>>,
    pub typed_number_as_text: Option<::std::borrow::Cow<'a, Value>>,
    pub typed_flag_as_number: Option<::std::borrow::Cow<'a, Value>>,
    pub typed_flag_as_flag: Option<bool>,
    pub typed_flag_as_text: Option<::std::borrow::Cow<'a, Value>>,
    pub typed_text_as_number: Option<::std::borrow::Cow<'a, Value>>,
    pub typed_text_as_flag: Option<::std::borrow::Cow<'a, Value>>,
    pub typed_text_as_text: Option<::std::borrow::Cow<'a, str>>,
    pub saw_whole: Option<::std::borrow::Cow<'a, str>>,
    pub saw_typed: Option<::std::borrow::Cow<'a, str>>,
    pub scaled: Option<f64>,
    pub stepped: Option<f64>,
    pub picked: Option<f64>,
    pub above: Option<bool>,
    pub size: Option<::std::borrow::Cow<'a, Value>>,
    pub count: Option<::std::borrow::Cow<'a, Value>>,
    pub small: Option<f64>,
    pub maybe: Option<::std::borrow::Cow<'a, Value>>,
    pub greeting: Option<::std::borrow::Cow<'a, str>>,
    pub saw_computed: Option<::std::borrow::Cow<'a, str>>,
}
/// CopyWholeFilter
fn cup_01_copy_whole_filter(payload: &mut CopiesWork<'_>) -> Result<(), StepError> {
    if let Some(copied) = payload.number.map(Value::from) {
        payload.whole_number_as_number = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied.clone()),
        ));
        payload.whole_number_as_flag = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied.clone()),
        ));
        payload.whole_number_as_text = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied),
        ));
    }
    if let Some(copied) = payload.flag.map(Value::from) {
        payload.whole_flag_as_number = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied.clone()),
        ));
        payload.whole_flag_as_flag = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
            copied.clone(),
        )));
        payload.whole_flag_as_text = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
            copied,
        )));
    }
    if let Some(copied) = payload.text.as_deref().map(Value::from) {
        payload.whole_text_as_number = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied.clone()),
        ));
        payload.whole_text_as_flag = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
            copied.clone(),
        )));
        payload.whole_text_as_text = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
            copied,
        )));
    }
    Ok(())
}
/// CopyTypedFilter
fn cup_02_copy_typed_filter(payload: &mut CopiesWork<'_>) -> Result<(), StepError> {
    if let Some(copied) = payload.number {
        payload.typed_number_as_number = Some(::core::convert::Into::into(copied));
        payload.typed_number_as_flag = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied),
        ));
        payload.typed_number_as_text = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied),
        ));
    }
    if let Some(copied) = payload.flag {
        payload.typed_flag_as_number = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied),
        ));
        payload.typed_flag_as_flag = Some(::core::convert::Into::into(copied));
        payload.typed_flag_as_text = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
            copied,
        )));
    }
    if let Some(copied) = payload.text.as_deref().map(String::from) {
        payload.typed_text_as_number = Some(::std::borrow::Cow::Owned(
            ::core::convert::Into::into(copied.clone()),
        ));
        payload.typed_text_as_flag = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
            copied.clone(),
        )));
        payload.typed_text_as_text = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
            copied,
        )));
    }
    Ok(())
}
/// ReadCopiesFilter
fn cup_03_read_copies_filter(payload: &mut CopiesWork<'_>) -> Result<(), StepError> {
    let whole_number_as_number = payload
        .whole_number_as_number
        .as_deref()
        .and_then(Value::as_f64);
    let whole_number_as_flag = payload
        .whole_number_as_flag
        .as_deref()
        .and_then(Value::as_bool);
    let whole_number_as_text = payload
        .whole_number_as_text
        .as_deref()
        .and_then(Value::as_str);
    let whole_flag_as_number = payload
        .whole_flag_as_number
        .as_deref()
        .and_then(Value::as_f64);
    let whole_flag_as_flag = payload
        .whole_flag_as_flag
        .as_deref()
        .and_then(Value::as_bool);
    let whole_flag_as_text = payload
        .whole_flag_as_text
        .as_deref()
        .and_then(Value::as_str);
    let whole_text_as_number = payload
        .whole_text_as_number
        .as_deref()
        .and_then(Value::as_f64);
    let whole_text_as_flag = payload
        .whole_text_as_flag
        .as_deref()
        .and_then(Value::as_bool);
    let whole_text_as_text = payload
        .whole_text_as_text
        .as_deref()
        .and_then(Value::as_str);
    let typed_number_as_number = payload.typed_number_as_number;
    let typed_number_as_flag = payload
        .typed_number_as_flag
        .as_deref()
        .and_then(Value::as_bool);
    let typed_number_as_text = payload
        .typed_number_as_text
        .as_deref()
        .and_then(Value::as_str);
    let typed_flag_as_number = payload
        .typed_flag_as_number
        .as_deref()
        .and_then(Value::as_f64);
    let typed_flag_as_flag = payload.typed_flag_as_flag;
    let typed_flag_as_text = payload
        .typed_flag_as_text
        .as_deref()
        .and_then(Value::as_str);
    let typed_text_as_number = payload
        .typed_text_as_number
        .as_deref()
        .and_then(Value::as_f64);
    let typed_text_as_flag = payload
        .typed_text_as_flag
        .as_deref()
        .and_then(Value::as_bool);
    let typed_text_as_text = payload.typed_text_as_text.as_deref();
    let whole = format!(
        "{:?}",
        (
            (
                whole_number_as_number,
                whole_number_as_flag,
                whole_number_as_text
            ),
            (whole_flag_as_number, whole_flag_as_flag, whole_flag_as_text),
            (whole_text_as_number, whole_text_as_flag, whole_text_as_text)
        )
    );
    let typed = format!(
        "{:?}",
        (
            (
                typed_number_as_number,
                typed_number_as_flag,
                typed_number_as_text
            ),
            (typed_flag_as_number, typed_flag_as_flag, typed_flag_as_text),
            (typed_text_as_number, typed_text_as_flag, typed_text_as_text)
        )
    );
    payload.saw_whole = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        whole,
    )));
    payload.saw_typed = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        typed,
    )));
    Ok(())
}
/// ComputedFilter
fn cup_04_computed_filter(payload: &mut CopiesWork<'_>) -> Result<(), StepError> {
    let number = payload.number;
    if let Some(number) = number {
        payload.scaled = Some(::core::convert::Into::into(number * 0.5));
    }
    let number = number.map(|value| value + 1.0).unwrap_or(0.0);
    payload.stepped = Some(::core::convert::Into::into(number.max(2.0).round()));
    let picked = match payload.flag {
        Some(true) => number,
        Some(false) => -1.0,
        None => return Err("there is no flag".into()),
    };
    payload.picked = Some(::core::convert::Into::into(picked));
    let number = number > 1.0;
    payload.above = Some(::core::convert::Into::into(number));
    let text = payload.text.as_deref();
    let text = text.ok_or("there is no text")?.to_owned();
    let size = text.len();
    payload.size = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(size)));
    let count = 3;
    payload.count = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        count,
    )));
    payload.small = Some(::core::convert::Into::into(size as u8));
    payload.maybe = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        text.parse::<f64>().ok(),
    )));
    payload.greeting = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        text + "!",
    )));
    Ok(())
}
/// ReadComputedFilter
fn cup_05_read_computed_filter(payload: &mut CopiesWork<'_>) -> Result<(), StepError> {
    let scaled = payload.scaled;
    let stepped = payload.stepped;
    let picked = payload.picked;
    let above = payload.above;
    let size = payload.size.as_deref().and_then(Value::as_f64);
    let count = payload.count.as_deref().and_then(Value::as_f64);
    let small = payload.small;
    let maybe = payload.maybe.as_deref().and_then(Value::as_f64);
    let greeting = payload.greeting.as_deref();
    let saw = format!(
        "{:?}",
        (scaled, stepped, picked, above, size, count, small, maybe, greeting)
    );
    payload.saw_computed = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(saw)));
    Ok(())
}
/// Runs the steps of CopiesPipeline, in order. The caller's text is read where
/// it is: only the text that no step wrote is copied into the output.
pub fn run(input: &CopiesData) -> Result<CopiesData, StepError> {
    run_observed(input, &mut ())
}
/// `run`, telling `observer` what happens.
pub fn run_observed<O: for<'a> Observer<CopiesWork<'a>>>(
    input: &CopiesData,
    observer: &mut O,
) -> Result<CopiesData, StepError> {
    let mut payload = CopiesWork {
        number: input.number,
        whole_number_as_number: input
            .whole_number_as_number
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        whole_number_as_flag: input
            .whole_number_as_flag
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        whole_number_as_text: input
            .whole_number_as_text
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        flag: input.flag,
        whole_flag_as_number: input
            .whole_flag_as_number
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        whole_flag_as_flag: input
            .whole_flag_as_flag
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        whole_flag_as_text: input
            .whole_flag_as_text
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        text: input.text.as_deref().map(::std::borrow::Cow::Borrowed),
        whole_text_as_number: input
            .whole_text_as_number
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        whole_text_as_flag: input
            .whole_text_as_flag
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        whole_text_as_text: input
            .whole_text_as_text
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        typed_number_as_number: input.typed_number_as_number,
        typed_number_as_flag: input
            .typed_number_as_flag
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        typed_number_as_text: input
            .typed_number_as_text
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        typed_flag_as_number: input
            .typed_flag_as_number
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        typed_flag_as_flag: input.typed_flag_as_flag,
        typed_flag_as_text: input
            .typed_flag_as_text
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        typed_text_as_number: input
            .typed_text_as_number
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        typed_text_as_flag: input
            .typed_text_as_flag
            .as_ref()
            .map(::std::borrow::Cow::Borrowed),
        typed_text_as_text: input
            .typed_text_as_text
            .as_deref()
            .map(::std::borrow::Cow::Borrowed),
        saw_whole: input.saw_whole.as_deref().map(::std::borrow::Cow::Borrowed),
        saw_typed: input.saw_typed.as_deref().map(::std::borrow::Cow::Borrowed),
        scaled: input.scaled,
        stepped: input.stepped,
        picked: input.picked,
        above: input.above,
        size: input.size.as_ref().map(::std::borrow::Cow::Borrowed),
        count: input.count.as_ref().map(::std::borrow::Cow::Borrowed),
        small: input.small,
        maybe: input.maybe.as_ref().map(::std::borrow::Cow::Borrowed),
        greeting: input.greeting.as_deref().map(::std::borrow::Cow::Borrowed),
        saw_computed: input
            .saw_computed
            .as_deref()
            .map(::std::borrow::Cow::Borrowed),
    };
    observer.before(None, &payload);
    let started = start::<CopiesWork<'_>, O>(observer);
    observer.before(Some("CopyWholeFilter"), &payload);
    match cup_01_copy_whole_filter(&mut payload) {
        Ok(()) => observer.executed("CopyWholeFilter"),
        Err(error) => {
            took(observer, "CopyWholeFilter", started);
            return Err(failed(observer, "CopyWholeFilter", error, &payload));
        }
    }
    observer.after(Some("CopyWholeFilter"), &payload);
    took(observer, "CopyWholeFilter", started);
    let started = start::<CopiesWork<'_>, O>(observer);
    observer.before(Some("CopyTypedFilter"), &payload);
    match cup_02_copy_typed_filter(&mut payload) {
        Ok(()) => observer.executed("CopyTypedFilter"),
        Err(error) => {
            took(observer, "CopyTypedFilter", started);
            return Err(failed(observer, "CopyTypedFilter", error, &payload));
        }
    }
    observer.after(Some("CopyTypedFilter"), &payload);
    took(observer, "CopyTypedFilter", started);
    let started = start::<CopiesWork<'_>, O>(observer);
    observer.before(Some("ReadCopiesFilter"), &payload);
    match cup_03_read_copies_filter(&mut payload) {
        Ok(()) => observer.executed("ReadCopiesFilter"),
        Err(error) => {
            took(observer, "ReadCopiesFilter", started);
            return Err(failed(observer, "ReadCopiesFilter", error, &payload));
        }
    }
    observer.after(Some("ReadCopiesFilter"), &payload);
    took(observer, "ReadCopiesFilter", started);
    let started = start::<CopiesWork<'_>, O>(observer);
    observer.before(Some("ComputedFilter"), &payload);
    match cup_04_computed_filter(&mut payload) {
        Ok(()) => observer.executed("ComputedFilter"),
        Err(error) => {
            took(observer, "ComputedFilter", started);
            return Err(failed(observer, "ComputedFilter", error, &payload));
        }
    }
    observer.after(Some("ComputedFilter"), &payload);
    took(observer, "ComputedFilter", started);
    let started = start::<CopiesWork<'_>, O>(observer);
    observer.before(Some("ReadComputedFilter"), &payload);
    match cup_05_read_computed_filter(&mut payload) {
        Ok(()) => observer.executed("ReadComputedFilter"),
        Err(error) => {
            took(observer, "ReadComputedFilter", started);
            return Err(failed(observer, "ReadComputedFilter", error, &payload));
        }
    }
    observer.after(Some("ReadComputedFilter"), &payload);
    took(observer, "ReadComputedFilter", started);
    observer.after(None, &payload);
    Ok(CopiesData {
        number: payload.number,
        whole_number_as_number: payload
            .whole_number_as_number
            .map(::std::borrow::Cow::into_owned),
        whole_number_as_flag: payload
            .whole_number_as_flag
            .map(::std::borrow::Cow::into_owned),
        whole_number_as_text: payload
            .whole_number_as_text
            .map(::std::borrow::Cow::into_owned),
        flag: payload.flag,
        whole_flag_as_number: payload
            .whole_flag_as_number
            .map(::std::borrow::Cow::into_owned),
        whole_flag_as_flag: payload
            .whole_flag_as_flag
            .map(::std::borrow::Cow::into_owned),
        whole_flag_as_text: payload
            .whole_flag_as_text
            .map(::std::borrow::Cow::into_owned),
        text: payload.text.map(::std::borrow::Cow::into_owned),
        whole_text_as_number: payload
            .whole_text_as_number
            .map(::std::borrow::Cow::into_owned),
        whole_text_as_flag: payload
            .whole_text_as_flag
            .map(::std::borrow::Cow::into_owned),
        whole_text_as_text: payload
            .whole_text_as_text
            .map(::std::borrow::Cow::into_owned),
        typed_number_as_number: payload.typed_number_as_number,
        typed_number_as_flag: payload
            .typed_number_as_flag
            .map(::std::borrow::Cow::into_owned),
        typed_number_as_text: payload
            .typed_number_as_text
            .map(::std::borrow::Cow::into_owned),
        typed_flag_as_number: payload
            .typed_flag_as_number
            .map(::std::borrow::Cow::into_owned),
        typed_flag_as_flag: payload.typed_flag_as_flag,
        typed_flag_as_text: payload
            .typed_flag_as_text
            .map(::std::borrow::Cow::into_owned),
        typed_text_as_number: payload
            .typed_text_as_number
            .map(::std::borrow::Cow::into_owned),
        typed_text_as_flag: payload
            .typed_text_as_flag
            .map(::std::borrow::Cow::into_owned),
        typed_text_as_text: payload
            .typed_text_as_text
            .map(::std::borrow::Cow::into_owned),
        saw_whole: payload.saw_whole.map(::std::borrow::Cow::into_owned),
        saw_typed: payload.saw_typed.map(::std::borrow::Cow::into_owned),
        scaled: payload.scaled,
        stepped: payload.stepped,
        picked: payload.picked,
        above: payload.above,
        size: payload.size.map(::std::borrow::Cow::into_owned),
        count: payload.count.map(::std::borrow::Cow::into_owned),
        small: payload.small,
        maybe: payload.maybe.map(::std::borrow::Cow::into_owned),
        greeting: payload.greeting.map(::std::borrow::Cow::into_owned),
        saw_computed: payload.saw_computed.map(::std::borrow::Cow::into_owned),
    })
}
