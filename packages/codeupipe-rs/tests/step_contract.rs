// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
//! Step contracts in Rust: what the shared cases (conformance/cases/contract.json) do not show.
use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use codeupipe::{
    AsyncFilter, AsyncTap, Conditions, Filter, KeyPredicate, KeyType, Map, NamedPipeline, Payload,
    Pipeline, PipelineData, Predicate, StepContractError, StepError, StepFuture, Tap, Value,
};

struct BelowPredicate {
    key: String,
    most: f64,
}

impl Predicate for BelowPredicate {
    fn test(&self, payload: &Payload) -> bool {
        let value = payload.get(&self.key).and_then(Value::as_f64);
        value.is_some_and(|value| value < self.most)
    }
}

/// Its conditions are about its settings.
struct DiscountFilter {
    key: String,
    most: f64,
}

impl Filter for DiscountFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        payload.insert("done", true);
        Ok(())
    }
    fn requires(&self) -> Conditions {
        vec![
            Box::new(KeyPredicate::new(&self.key, KeyType::Number)),
            Box::new(BelowPredicate {
                key: self.key.clone(),
                most: self.most,
            }),
        ]
    }
}

fn payload(price: impl Into<Value>) -> Payload {
    Payload::from_map(Map::from([("price", price.into())]))
}

fn discount() -> DiscountFilter {
    DiscountFilter {
        key: "price".to_string(),
        most: 10.0,
    }
}

#[test]
fn the_error_has_the_step_the_side_and_the_condition_and_not_the_value() {
    let mut pipeline = Pipeline::new();
    pipeline.add_filter(discount());
    pipeline.add_filter(discount());
    assert!(pipeline.run(&payload(1)).is_ok());

    let error = pipeline.run(&payload("secret")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "DiscountFilter requires KeyPredicate(price, number)"
    );
    let error = pipeline.run(&payload(9876)).unwrap_err();
    assert_eq!(
        error.downcast_ref::<StepContractError>(),
        Some(&StepContractError {
            step: "DiscountFilter".to_string(),
            side: "requires",
            condition: "BelowPredicate".to_string(),
        })
    );
}

/// With `true`, its promise is false.
struct LateFilter(bool);

impl Filter for LateFilter {
    fn call(&self, _payload: &mut Payload) -> Result<(), StepError> {
        Ok(())
    }
    fn ensures(&self) -> Conditions {
        if self.0 {
            vec![Box::new(KeyPredicate::new("late", None))]
        } else {
            Conditions::new()
        }
    }
}

#[test]
fn the_second_step_of_a_type_is_named_with_its_number() {
    let mut pipeline = Pipeline::new();
    pipeline.add_filter(LateFilter(false));
    pipeline.add_filter(LateFilter(true));
    let error = pipeline.run(&Payload::new()).unwrap_err();
    assert_eq!(error.to_string(), "LateFilter#2 ensures KeyPredicate(late)");
    assert_eq!(pipeline.state().executed(), ["LateFilter"]);
}

struct PricingPipeline;

impl NamedPipeline for PricingPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(discount());
    }
    fn requires(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("price", KeyType::Number))]
    }
    fn ensures(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("total", KeyType::Number))]
    }
}

#[test]
fn a_named_pipeline_is_named_by_its_type_also_when_it_is_nested_twice() {
    let pipeline = Pipeline::named(PricingPipeline);
    let error = pipeline.run(&Payload::new()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "PricingPipeline requires KeyPredicate(price, number)"
    );

    let mut outer = Pipeline::new();
    outer.add_pipeline(Pipeline::named(PricingPipeline));
    outer.add_pipeline(Pipeline::named(PricingPipeline));
    let error = outer.run(&payload(1)).unwrap_err();
    assert_eq!(
        error.to_string(),
        "PricingPipeline ensures KeyPredicate(total, number)"
    );
}

/// Counts how often it is asked for its conditions.
struct AskedFilter(Arc<AtomicUsize>);

impl Filter for AskedFilter {
    fn call(&self, _payload: &mut Payload) -> Result<(), StepError> {
        Ok(())
    }
    fn requires(&self) -> Conditions {
        self.0.fetch_add(1, Ordering::Relaxed);
        Conditions::new()
    }
}

#[test]
fn the_conditions_are_read_once_when_the_step_is_added() {
    let asked = Arc::new(AtomicUsize::new(0));
    let mut pipeline = Pipeline::new();
    pipeline.add_filter(AskedFilter(Arc::clone(&asked)));
    assert_eq!(asked.load(Ordering::Relaxed), 1);
    for _ in 0..3 {
        pipeline.run(&Payload::new()).unwrap();
    }
    assert_eq!(asked.load(Ordering::Relaxed), 1);
}

#[test]
fn a_valve_can_ask_a_key_predicate() {
    let mut pipeline = Pipeline::new();
    pipeline.add_valve(KeyPredicate::new("price", KeyType::Number), discount());
    pipeline.run(&payload("text")).unwrap();
    assert_eq!(pipeline.state().skipped(), ["DiscountFilter"]);
}

struct WaitFilter;

impl AsyncFilter for WaitFilter {
    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {
        Box::pin(async move {
            payload.insert("waited", true);
            Ok(())
        })
    }
    fn requires(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("price", KeyType::Number))]
    }
    fn ensures(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("price", None))]
    }
}

struct WaitTap;

impl AsyncTap for WaitTap {
    fn observe<'a>(&'a self, _payload: &'a Payload) -> StepFuture<'a> {
        Box::pin(async { panic!("observe is not called") })
    }
    fn requires(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("other", None))]
    }
}

struct NoWake;

impl Wake for NoWake {
    fn wake(self: Arc<Self>) {}
}

fn ready<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(NoWake));
    match pin!(future).poll(&mut Context::from_waker(&waker)) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the steps of these tests do not wait"),
    }
}

#[test]
fn async_steps_have_step_contracts() {
    let mut pipeline = Pipeline::new();
    pipeline.add_tap(WaitTap);
    pipeline.add_filter(WaitFilter);
    ready(pipeline.run_async(&payload(1))).unwrap();
    let state = pipeline.state();
    assert_eq!(state.executed(), ["WaitTap", "WaitFilter"]);
    assert_eq!(
        state.errors()[0].1.to_string(),
        "WaitTap requires KeyPredicate(other)"
    );
    let error = ready(pipeline.run_async(&payload(true))).unwrap_err();
    assert_eq!(
        error.to_string(),
        "WaitFilter requires KeyPredicate(price, number)"
    );
}

#[derive(Clone)]
struct Order {
    price: f64,
}

impl PipelineData for Order {}

struct PaidPredicate;

impl Predicate<Order> for PaidPredicate {
    fn test(&self, order: &Order) -> bool {
        order.price > 0.0
    }
}

struct ShipTap;

impl Tap<Order> for ShipTap {
    fn observe(&self, _order: &Order) -> Result<(), StepError> {
        Ok(())
    }
    fn requires(&self) -> Conditions<Order> {
        vec![Box::new(PaidPredicate), Box::new(PaidPredicate)]
    }
}

#[test]
fn a_type_of_your_own_has_conditions_of_your_own() {
    let mut pipeline = Pipeline::new();
    pipeline.add_tap(ShipTap);
    pipeline.run(&Order { price: 0.0 }).unwrap();
    assert_eq!(
        pipeline.state().errors()[0].1.to_string(),
        "ShipTap requires PaidPredicate"
    );
}
