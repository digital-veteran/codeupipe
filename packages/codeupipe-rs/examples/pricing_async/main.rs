//! cargo run --example pricing_async: run the pipeline with an async step, with run_async.
mod at_least_predicate;
mod audit_tap;
mod discount_filter;
mod mark_bulk_filter;
mod pricing_pipeline;

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use codeupipe::{Map, Payload, Pipeline, StepError};

use pricing_pipeline::PricingPipeline;

/// A small executor for the example: the crate brings none. The run here
/// never waits for more than its own steps.
// cup: allow-plain the example's executor: the crate brings none
fn block_on<F: Future>(future: F) -> F::Output {
    const VTABLE: RawWakerVTable = RawWakerVTable::new(
        |_| RawWaker::new(std::ptr::null(), &VTABLE),
        |_| {},
        |_| {},
        |_| {},
    );
    // SAFETY: each function of the table ignores its pointer.
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(out) = future.as_mut().poll(&mut context) {
            return out;
        }
    }
}

fn main() -> Result<(), StepError> {
    let pipeline = Pipeline::named(PricingPipeline);
    let input = Payload::from_map(Map::from([("price", 100.0), ("qty", 12.0)]));
    let result = block_on(pipeline.run_async(&input))?;
    println!("result:   {:?}", result.to_dict());
    Ok(())
}
