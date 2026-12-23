use codeupipe::{NamedPipeline, Pipeline};

use super::discount_filter::DiscountFilter;
use super::has_price_predicate::HasPricePredicate;

pub struct BulkOrderPipeline;

impl NamedPipeline for BulkOrderPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_valve(HasPricePredicate, DiscountFilter { rate: 0.25 });
    }
}
