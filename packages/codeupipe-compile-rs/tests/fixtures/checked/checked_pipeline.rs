// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, KeyPredicate, KeyType, NamedPipeline, Pipeline};

use super::label_pipeline::LabelPipeline;
use super::limit_predicate::LimitPredicate;
use super::pay_filter::PayFilter;
use super::read_tap::ReadTap;

/// A step contract on each kind of step, and on the pipeline. The key `extra`
/// is only in a condition, so it is any value.
pub struct CheckedPipeline;

impl NamedPipeline for CheckedPipeline {
    fn add_steps(&self, pipeline: &mut Pipeline) {
        pipeline.add_tap(ReadTap);
        pipeline.add_filter(PayFilter);
        pipeline.add_pipeline(Pipeline::named(LabelPipeline));
    }

    fn requires(&self) -> Conditions {
        vec![
            Box::new(KeyPredicate::new("extra", KeyType::Map)),
            Box::new(LimitPredicate {
                key: "price".to_string(),
                most: 5000.0,
            }),
        ]
    }

    fn ensures(&self) -> Conditions {
        vec![Box::new(LimitPredicate {
            key: "qty".to_string(),
            most: 100.0,
        })]
    }
}
