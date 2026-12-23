use codeupipe::{NamedPipeline, Pipeline};

use crate::clippy_filter::ClippyFilter;
use crate::conformance_filter::ConformanceFilter;
use crate::format_filter::FormatFilter;
use crate::lint_filter::LintFilter;
use crate::test_filter::TestFilter;

pub struct GatePipeline;

impl NamedPipeline for GatePipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(FormatFilter);
        pipeline.add_filter(ClippyFilter);
        pipeline.add_filter(TestFilter);
        pipeline.add_filter(LintFilter);
        pipeline.add_filter(ConformanceFilter);
    }
}
