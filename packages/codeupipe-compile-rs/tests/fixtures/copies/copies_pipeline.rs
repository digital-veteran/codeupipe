// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{NamedPipeline, Pipeline};

use super::computed_filter::ComputedFilter;
use super::copy_typed_filter::CopyTypedFilter;
use super::copy_whole_filter::CopyWholeFilter;
use super::read_computed_filter::ReadComputedFilter;
use super::read_copies_filter::ReadCopiesFilter;

/// Copies a number, a flag and a text to keys that a later step reads as each type.
pub struct CopiesPipeline;

impl NamedPipeline for CopiesPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(CopyWholeFilter);
        pipeline.add_filter(CopyTypedFilter);
        pipeline.add_filter(ReadCopiesFilter);
        pipeline.add_filter(ComputedFilter { rate: 0.5 });
        pipeline.add_filter(ReadComputedFilter);
    }
}
