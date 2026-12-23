use crate::async_filter::AsyncFilter;
use crate::filter::Filter;

/// What a Filter step or a Valve runs.
pub enum Work<P> {
    Sync(Box<dyn Filter<P>>),
    Async(Box<dyn AsyncFilter<P>>),
}
