use crate::async_tap::AsyncTap;
use crate::payload::Payload;
use crate::step_kind::{AsyncKind, SyncKind};
use crate::tap::Tap;
use crate::tap_work::TapWork;

/// What `add_tap` takes: a `Tap` or an `AsyncTap`. You do not implement this;
/// implement one of those two.
pub trait TapOrAsyncTap<P = Payload, Kind = SyncKind> {
    #[doc(hidden)]
    fn into_tap(self) -> TapWork<P>;
}

impl<P, T: Tap<P> + 'static> TapOrAsyncTap<P, SyncKind> for T {
    fn into_tap(self) -> TapWork<P> {
        TapWork::Sync(Box::new(self))
    }
}

impl<P, T: AsyncTap<P> + 'static> TapOrAsyncTap<P, AsyncKind> for T {
    fn into_tap(self) -> TapWork<P> {
        TapWork::Async(Box::new(self))
    }
}
