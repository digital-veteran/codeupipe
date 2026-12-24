// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::{NamedPipeline, Pipeline};

/// A named pipeline type. The runner adds the steps of the case after it is made.
pub struct NestedPipeline;

impl NamedPipeline for NestedPipeline {
    fn add_steps(&self, _pipeline: &mut Pipeline) {}
}
