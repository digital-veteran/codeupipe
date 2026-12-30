// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The compiled async modules give what `Pipeline::run_async` gives, and a run
// of theirs is Send, so that a library can spawn it on a threaded executor.
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use codeupipe::{NamedPipeline, Payload, Pipeline, Value};

#[path = "expected/async_filter.rs"]
mod compiled_filter;
#[path = "expected/async_nested.rs"]
mod compiled_nested;
#[path = "expected/async_valve.rs"]
mod compiled_valve;
#[allow(dead_code)]
#[path = "fixtures/async_steps/pipelines.rs"]
mod pipelines;
#[allow(dead_code)]
#[path = "fixtures/async_steps/steps.rs"]
mod steps;

struct Spin;

impl Wake for Spin {
    fn wake(self: Arc<Self>) {}
}

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(Spin));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

/// `n` after the live run, and that it did not fail.
fn live(pipeline: impl NamedPipeline + 'static, n: Option<f64>) -> Option<f64> {
    let mut input = Payload::new();
    if let Some(n) = n {
        input.insert("n", n);
    }
    let output = block_on(Pipeline::named(pipeline).run_async(&input)).unwrap();
    output.get("n").and_then(Value::as_f64)
}

const INPUTS: [Option<f64>; 5] = [None, Some(0.0), Some(4.5), Some(10.0), Some(-3.0)];

#[test]
fn a_compiled_async_run_gives_what_the_live_one_gives() {
    for n in INPUTS {
        let compiled = block_on(compiled_filter::run_async(
            &compiled_filter::AsyncFilterData { n },
        ));
        assert_eq!(compiled.unwrap().n, live(pipelines::AsyncFilterPipeline, n));
        let compiled = block_on(compiled_nested::run_async(
            &compiled_nested::AsyncNestedData { n },
        ));
        assert_eq!(compiled.unwrap().n, live(pipelines::AsyncNestedPipeline, n));
        let compiled = block_on(compiled_valve::run_async(&compiled_valve::AsyncValveData {
            n,
        }));
        assert_eq!(compiled.unwrap().n, live(pipelines::AsyncValvePipeline, n));
    }
}

fn assert_send<T: Send>(_: &T) {}

fn spawnable<O>(input: &compiled_filter::AsyncFilterData, observer: &mut O)
where
    O: compiled_filter::AsyncObserver<compiled_filter::AsyncFilterData>,
{
    assert_send(&compiled_filter::run_observed_async(input, observer));
}

#[test]
fn a_run_is_send_also_with_an_observer_of_any_type() {
    let input = compiled_filter::AsyncFilterData { n: Some(1.0) };
    assert_send(&compiled_filter::run_async(&input));
    spawnable(&input, &mut ());
    spawnable(&input, &mut compiled_filter::RunState::default());
}
