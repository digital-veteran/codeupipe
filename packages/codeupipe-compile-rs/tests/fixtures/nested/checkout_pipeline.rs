use codeupipe::{NamedPipeline, Pipeline};

use super::bulk_order_pipeline::BulkOrderPipeline;
use super::flat_fee_filter::FlatFeeFilter;

pub struct CheckoutPipeline;

impl NamedPipeline for CheckoutPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_pipeline(Pipeline::named(BulkOrderPipeline));
        pipeline.add_filter(FlatFeeFilter);
    }
}
