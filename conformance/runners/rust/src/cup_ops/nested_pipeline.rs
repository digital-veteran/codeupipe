// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, NamedPipeline, Pipeline};

use super::Contract;

/// A named pipeline type, with the step contract of the case. The runner adds
/// the steps of the case after it is made.
pub struct NestedPipeline(pub Contract);

impl NamedPipeline for NestedPipeline {
    fn add_steps(&self, _pipeline: &mut Pipeline) {}
    fn requires(&self) -> Conditions {
        Contract::conditions(&self.0.requires)
    }
    fn ensures(&self) -> Conditions {
        Contract::conditions(&self.0.ensures)
    }
}
