use crate::async_tap::AsyncTap;
use crate::tap::Tap;

/// What a Tap step runs.
pub enum TapWork<P> {
    Sync(Box<dyn Tap<P>>),
    Async(Box<dyn AsyncTap<P>>),
}
