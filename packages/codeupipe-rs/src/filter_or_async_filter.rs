use crate::async_filter::AsyncFilter;
use crate::filter::Filter;
use crate::payload::Payload;
use crate::step_kind::{AsyncKind, SyncKind};
use crate::work::Work;

/// What `add_filter` and `add_valve` take: a `Filter` or an `AsyncFilter`.
/// You do not implement this; implement one of those two. A type that
/// implements both is ambiguous, and does not compile as a step.
pub trait FilterOrAsyncFilter<P = Payload, Kind = SyncKind> {
    #[doc(hidden)]
    fn into_work(self) -> Work<P>;
}

impl<P, F: Filter<P> + 'static> FilterOrAsyncFilter<P, SyncKind> for F {
    fn into_work(self) -> Work<P> {
        Work::Sync(Box::new(self))
    }
}

impl<P, F: AsyncFilter<P> + 'static> FilterOrAsyncFilter<P, AsyncKind> for F {
    fn into_work(self) -> Work<P> {
        Work::Async(Box::new(self))
    }
}
