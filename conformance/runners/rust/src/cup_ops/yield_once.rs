use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// Pending one time, so that an async step really stops and goes on.
#[derive(Default)]
pub struct YieldOnce(bool);

// cup: allow-plain the future that the async steps of the runner wait on
impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}
