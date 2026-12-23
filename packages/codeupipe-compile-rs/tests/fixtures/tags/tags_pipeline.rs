// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{NamedPipeline, Pipeline};

use super::add_tag_filter::AddTagFilter;
use super::summary_filter::SummaryFilter;
use super::tagged_predicate::TaggedPredicate;

/// Lists, nested objects and keys of any value.
pub struct TagsPipeline;

impl NamedPipeline for TagsPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_valve(TaggedPredicate, AddTagFilter);
        pipeline.add_filter(SummaryFilter);
    }
}
