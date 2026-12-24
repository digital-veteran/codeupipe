// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
//! Written by codeupipe-compile from CheckedPipeline. Do not edit it: compile again.
//!
//! Plain Rust, with no codeupipe: a struct with one field for each key that
//! the steps use, and one function for each step. An Observer can watch a
//! run. A Tap failure does not stop the run.
/// The error of a step.
pub type StepError = Box<dyn std::error::Error + Send + Sync>;
/// The data of CheckedPipeline: one field for each key that its steps use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CheckedData {
    /// The key "extra".
    pub extra: Option<Value>,
    /// The key "price".
    pub price: Option<f64>,
    /// The key "qty".
    pub qty: Option<f64>,
    /// The key "items".
    pub items: Option<Value>,
    /// The key "paid".
    pub paid: Option<bool>,
    /// The key "label".
    pub label: Option<String>,
    /// The key "name".
    pub name: Option<String>,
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
/// The data while the steps of CheckedPipeline run. Text that no step has
/// written yet is the caller's, borrowed and not copied.
#[derive(Clone)]
pub struct CheckedWork<'a> {
    pub extra: Option<::std::borrow::Cow<'a, Value>>,
    pub price: Option<f64>,
    pub qty: Option<f64>,
    pub items: Option<::std::borrow::Cow<'a, Value>>,
    pub paid: Option<bool>,
    pub label: Option<::std::borrow::Cow<'a, str>>,
    pub name: Option<::std::borrow::Cow<'a, str>>,
}
/// KeyPredicate(extra, map)
fn cup_00_requires_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload
        .extra
        .as_deref()
        .is_some_and(|value| matches!(value, Value::Map(_)))
}
/// LimitPredicate
fn cup_00_requires_2_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.unwrap_or(0.0) <= 5000.0
}
/// LimitPredicate
fn cup_00_ensures_1_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.qty.unwrap_or(0.0) <= 100.0
}
/// ReadTap
fn cup_01_read_tap(payload: &CheckedWork<'_>) -> Result<(), StepError> {
    if payload.price.is_some() {
        Ok(())
    } else {
        Err("no price".into())
    }
}
/// KeyPredicate(items, list)
fn cup_01_requires_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload
        .items
        .as_deref()
        .is_some_and(|value| matches!(value, Value::List(_)))
}
/// PayFilter
fn cup_02_pay_filter(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    let price = payload.price.unwrap_or(0.0);
    if price < 0.0 {
        return Err("a price below 0".into());
    }
    if price > 0.0 {
        payload.paid = Some(::core::convert::Into::into(true));
    }
    Ok(())
}
/// KeyPredicate(paid, bool)
fn cup_02_ensures_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.paid.is_some()
}
/// KeyPredicate(items)
fn cup_03_requires_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.items.is_some()
}
/// KeyPredicate(label, string)
fn cup_03_ensures_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.label.is_some()
}
/// ReadTap
fn cup_04_read_tap(payload: &CheckedWork<'_>) -> Result<(), StepError> {
    if payload.price.is_some() {
        Ok(())
    } else {
        Err("no price".into())
    }
}
/// KeyPredicate(items, list)
fn cup_04_requires_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload
        .items
        .as_deref()
        .is_some_and(|value| matches!(value, Value::List(_)))
}
/// ScaleFilter
fn cup_05_scale_filter(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    let scaled = payload.price.unwrap_or(0.0) * 2.0;
    payload.price = Some(::core::convert::Into::into(scaled));
    Ok(())
}
/// KeyPredicate(price, number)
fn cup_05_requires_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.is_some()
}
/// LimitPredicate
fn cup_05_requires_2_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.unwrap_or(0.0) <= 1000.0
}
/// LimitPredicate
fn cup_05_ensures_1_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.unwrap_or(0.0) <= 2000.0
}
/// LimitPredicate
fn cup_05_ensures_2_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.unwrap_or(0.0) <= 500.0
}
/// ScaleFilter
fn cup_06_scale_filter(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    let scaled = payload.price.unwrap_or(0.0) * 3.0;
    payload.price = Some(::core::convert::Into::into(scaled));
    Ok(())
}
/// KeyPredicate(price, number)
fn cup_06_requires_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.is_some()
}
/// LimitPredicate
fn cup_06_requires_2_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.unwrap_or(0.0) <= 1000.0
}
/// LimitPredicate
fn cup_06_ensures_1_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.unwrap_or(0.0) <= 2000.0
}
/// LimitPredicate
fn cup_06_ensures_2_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.unwrap_or(0.0) <= 500.0
}
/// ScaleFilter
fn cup_07_scale_filter(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    let scaled = payload.qty.unwrap_or(0.0) * 1.5;
    payload.qty = Some(::core::convert::Into::into(scaled));
    Ok(())
}
/// KeyPredicate(qty, number)
fn cup_07_requires_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.qty.is_some()
}
/// LimitPredicate
fn cup_07_requires_2_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.qty.unwrap_or(0.0) <= 1000.0
}
/// LimitPredicate
fn cup_07_ensures_1_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.qty.unwrap_or(0.0) <= 2000.0
}
/// LimitPredicate
fn cup_07_ensures_2_limit_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.unwrap_or(0.0) <= 500.0
}
/// KeyPredicate(name, string)
fn cup_08_when_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.name.is_some()
}
/// LabelFilter
fn cup_08_label_filter(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    let name = payload.name.as_deref().unwrap_or("");
    payload.label = Some(::std::borrow::Cow::Owned(::core::convert::Into::into(
        format!("for {name}"),
    )));
    Ok(())
}
/// KeyPredicate(price)
fn cup_08_requires_1_key_predicate(payload: &CheckedWork<'_>) -> bool {
    payload.price.is_some()
}
/// ReadTap, with its step contract
fn cup_01_read_tap_checked(payload: &CheckedWork<'_>) -> Result<(), StepError> {
    if !cup_01_requires_1_key_predicate(payload) {
        return Err(unmet("ReadTap", "requires", "KeyPredicate(items, list)"));
    }
    cup_01_read_tap(payload)
}
/// PayFilter, with its step contract
fn cup_02_pay_filter_checked(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    cup_02_pay_filter(payload)?;
    if !cup_02_ensures_1_key_predicate(payload) {
        return Err(unmet("PayFilter", "ensures", "KeyPredicate(paid, bool)"));
    }
    Ok(())
}
/// ReadTap, with its step contract
fn cup_04_read_tap_checked(payload: &CheckedWork<'_>) -> Result<(), StepError> {
    if !cup_04_requires_1_key_predicate(payload) {
        return Err(unmet("ReadTap", "requires", "KeyPredicate(items, list)"));
    }
    cup_04_read_tap(payload)
}
/// ScaleFilter, with its step contract
fn cup_05_scale_filter_checked(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    if !cup_05_requires_1_key_predicate(payload) {
        return Err(unmet(
            "ScaleFilter",
            "requires",
            "KeyPredicate(price, number)",
        ));
    }
    if !cup_05_requires_2_limit_predicate(payload) {
        return Err(unmet("ScaleFilter", "requires", "LimitPredicate"));
    }
    cup_05_scale_filter(payload)?;
    if !cup_05_ensures_1_limit_predicate(payload) {
        return Err(unmet("ScaleFilter", "ensures", "LimitPredicate"));
    }
    if !cup_05_ensures_2_limit_predicate(payload) {
        return Err(unmet("ScaleFilter", "ensures", "LimitPredicate#2"));
    }
    Ok(())
}
/// ScaleFilter, with its step contract
fn cup_06_scale_filter_checked(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    if !cup_06_requires_1_key_predicate(payload) {
        return Err(unmet(
            "ScaleFilter#2",
            "requires",
            "KeyPredicate(price, number)",
        ));
    }
    if !cup_06_requires_2_limit_predicate(payload) {
        return Err(unmet("ScaleFilter#2", "requires", "LimitPredicate"));
    }
    cup_06_scale_filter(payload)?;
    if !cup_06_ensures_1_limit_predicate(payload) {
        return Err(unmet("ScaleFilter#2", "ensures", "LimitPredicate"));
    }
    if !cup_06_ensures_2_limit_predicate(payload) {
        return Err(unmet("ScaleFilter#2", "ensures", "LimitPredicate#2"));
    }
    Ok(())
}
/// ScaleFilter, with its step contract
fn cup_07_scale_filter_checked(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    if !cup_07_requires_1_key_predicate(payload) {
        return Err(unmet(
            "ScaleFilter#3",
            "requires",
            "KeyPredicate(qty, number)",
        ));
    }
    if !cup_07_requires_2_limit_predicate(payload) {
        return Err(unmet("ScaleFilter#3", "requires", "LimitPredicate"));
    }
    cup_07_scale_filter(payload)?;
    if !cup_07_ensures_1_limit_predicate(payload) {
        return Err(unmet("ScaleFilter#3", "ensures", "LimitPredicate"));
    }
    if !cup_07_ensures_2_limit_predicate(payload) {
        return Err(unmet("ScaleFilter#3", "ensures", "LimitPredicate#2"));
    }
    Ok(())
}
/// LabelFilter, with its step contract
fn cup_08_label_filter_checked(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    if !cup_08_requires_1_key_predicate(payload) {
        return Err(unmet("LabelFilter", "requires", "KeyPredicate(price)"));
    }
    cup_08_label_filter(payload)
}
fn cup_nested_01(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    cup_05_scale_filter_checked(payload)?;
    cup_06_scale_filter_checked(payload)?;
    cup_07_scale_filter_checked(payload)?;
    Ok(())
}
fn cup_nested_02(payload: &mut CheckedWork<'_>) -> Result<(), StepError> {
    if !cup_03_requires_1_key_predicate(payload) {
        return Err(unmet("LabelPipeline", "requires", "KeyPredicate(items)"));
    }
    let _ = cup_04_read_tap_checked(payload);
    cup_nested_01(payload)?;
    if cup_08_when_key_predicate(payload) {
        cup_08_label_filter_checked(payload)?;
    }
    if !cup_03_ensures_1_key_predicate(payload) {
        return Err(unmet(
            "LabelPipeline",
            "ensures",
            "KeyPredicate(label, string)",
        ));
    }
    Ok(())
}
/// Runs the steps of CheckedPipeline, in order. The caller's text is read where
/// it is: only the text that no step wrote is copied into the output.
pub fn run(input: &CheckedData) -> Result<CheckedData, StepError> {
    run_observed(input, &mut ())
}
/// `run`, telling `observer` what happens.
pub fn run_observed<O: for<'a> Observer<CheckedWork<'a>>>(
    input: &CheckedData,
    observer: &mut O,
) -> Result<CheckedData, StepError> {
    let mut payload = CheckedWork {
        extra: input.extra.as_ref().map(::std::borrow::Cow::Borrowed),
        price: input.price,
        qty: input.qty,
        items: input.items.as_ref().map(::std::borrow::Cow::Borrowed),
        paid: input.paid,
        label: input.label.as_deref().map(::std::borrow::Cow::Borrowed),
        name: input.name.as_deref().map(::std::borrow::Cow::Borrowed),
    };
    observer.before(None, &payload);
    if !cup_00_requires_1_key_predicate(&payload) {
        let error = unmet("CheckedPipeline", "requires", "KeyPredicate(extra, map)");
        observer.on_error(None, &error, &payload);
        return Err(error);
    }
    if !cup_00_requires_2_limit_predicate(&payload) {
        let error = unmet("CheckedPipeline", "requires", "LimitPredicate");
        observer.on_error(None, &error, &payload);
        return Err(error);
    }
    if let Err(error) = cup_01_read_tap_checked(&payload) {
        observer.tap_error("ReadTap", error);
    }
    observer.executed("ReadTap");
    let started = start::<CheckedWork<'_>, O>(observer);
    observer.before(Some("PayFilter"), &payload);
    match cup_02_pay_filter_checked(&mut payload) {
        Ok(()) => observer.executed("PayFilter"),
        Err(error) => {
            took(observer, "PayFilter", started);
            return Err(failed(observer, "PayFilter", error, &payload));
        }
    }
    observer.after(Some("PayFilter"), &payload);
    took(observer, "PayFilter", started);
    let started = start::<CheckedWork<'_>, O>(observer);
    observer.before(Some("LabelPipeline"), &payload);
    let kept = if O::READS_DATA {
        Some(payload.clone())
    } else {
        None
    };
    match cup_nested_02(&mut payload) {
        Ok(()) => observer.executed("LabelPipeline"),
        Err(error) => {
            if let Some(kept) = kept {
                payload = kept;
            }
            took(observer, "LabelPipeline", started);
            return Err(failed(observer, "LabelPipeline", error, &payload));
        }
    }
    observer.after(Some("LabelPipeline"), &payload);
    took(observer, "LabelPipeline", started);
    if !cup_00_ensures_1_limit_predicate(&payload) {
        let error = unmet("CheckedPipeline", "ensures", "LimitPredicate");
        observer.on_error(None, &error, &payload);
        return Err(error);
    }
    observer.after(None, &payload);
    Ok(CheckedData {
        extra: payload.extra.map(::std::borrow::Cow::into_owned),
        price: payload.price,
        qty: payload.qty,
        items: payload.items.map(::std::borrow::Cow::into_owned),
        paid: payload.paid,
        label: payload.label.map(::std::borrow::Cow::into_owned),
        name: payload.name.map(::std::borrow::Cow::into_owned),
    })
}
