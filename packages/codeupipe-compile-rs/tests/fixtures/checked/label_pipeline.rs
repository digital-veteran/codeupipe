// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, KeyPredicate, KeyType, NamedPipeline, Pipeline};

use super::label_filter::LabelFilter;
use super::read_tap::ReadTap;
use super::scale_pipeline::ScalePipeline;

/// A pipeline in a pipeline, with a step contract and with one inside.
pub struct LabelPipeline;

impl NamedPipeline for LabelPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_tap(ReadTap);
        pipeline.add_pipeline(Pipeline::named(ScalePipeline));
        pipeline.add_valve(KeyPredicate::new("name", KeyType::String), LabelFilter);
    }

    fn requires(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("items", None))]
    }

    fn ensures(&self) -> Conditions {
        vec![Box::new(KeyPredicate::new("label", KeyType::String))]
    }
}
