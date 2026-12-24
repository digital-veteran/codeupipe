// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{NamedPipeline, Pipeline};

use super::steps::{AddOne, AuditAsync, CheckedAsync, DoubleAsync, IsSmall, LogAsyncHook};

/// A sync Filter and an async one: the sync one is called without a wait.
pub struct AsyncFilterPipeline;

impl NamedPipeline for AsyncFilterPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(AddOne);
        pipeline.add_filter(DoubleAsync);
    }
}

/// An async Tap after an async Filter.
pub struct AsyncTapPipeline;

impl NamedPipeline for AsyncTapPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(DoubleAsync);
        pipeline.add_tap(AuditAsync);
    }
}

/// A Valve whose Filter waits: its Predicate is sync, and asks before the wait.
pub struct AsyncValvePipeline;

impl NamedPipeline for AsyncValvePipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_valve(IsSmall, DoubleAsync);
    }
}

/// A nested pipeline with an async step: the function of the nested steps waits.
pub struct AsyncNestedPipeline;

impl NamedPipeline for AsyncNestedPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(AddOne);
        pipeline.add_pipeline(Pipeline::named(AsyncInnerPipeline));
    }
}

pub struct AsyncInnerPipeline;

impl NamedPipeline for AsyncInnerPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(DoubleAsync);
    }
}

/// A Hook that waits: the module runs with `run_observed_async`.
pub struct AsyncHookPipeline;

impl NamedPipeline for AsyncHookPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.use_hook(LogAsyncHook);
        pipeline.add_filter(DoubleAsync);
    }
}

/// An async step with a step contract: its check is an `async` function too.
pub struct AsyncContractPipeline;

impl NamedPipeline for AsyncContractPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(CheckedAsync);
    }
}
