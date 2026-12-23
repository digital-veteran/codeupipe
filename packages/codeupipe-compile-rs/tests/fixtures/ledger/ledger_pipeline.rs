// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{NamedPipeline, Pipeline};

use super::audit_tap::AuditTap;
use super::draft_filter::DraftFilter;
use super::label_filter::LabelFilter;
use super::stamp_filter::StampFilter;

/// The Payload as a whole: to_dict, copy, merge, and a key with two types.
pub struct LedgerPipeline;

impl NamedPipeline for LedgerPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_filter(DraftFilter);
        pipeline.add_filter(StampFilter);
        pipeline.add_filter(LabelFilter);
        pipeline.add_tap(AuditTap);
    }
}
