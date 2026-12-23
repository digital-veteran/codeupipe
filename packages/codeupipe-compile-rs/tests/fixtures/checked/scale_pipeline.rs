// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{NamedPipeline, Pipeline};

use super::scale_filter::ScaleFilter;

/// Numbers only, so the steps work on the struct of the data itself.
pub struct ScalePipeline;

impl NamedPipeline for ScalePipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(ScaleFilter::new("price", 2.0));
        pipeline.add_filter(ScaleFilter::new("price", 3.0));
        pipeline.add_filter(ScaleFilter::new("qty", 1.5));
    }
}
