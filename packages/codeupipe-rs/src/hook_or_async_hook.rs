// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use crate::async_hook::AsyncHook;
use crate::hook::Hook;
use crate::hook_work::HookWork;
use crate::payload::Payload;
use crate::step_kind::{AsyncKind, SyncKind};

/// What `use_hook` takes: a `Hook` or an `AsyncHook`. You do not implement
/// this; implement one of those two.
pub trait HookOrAsyncHook<P = Payload, Kind = SyncKind> {
    #[doc(hidden)]
    fn into_hook(self) -> HookWork<P>;
}

impl<P, H: Hook<P> + 'static> HookOrAsyncHook<P, SyncKind> for H {
    fn into_hook(self) -> HookWork<P> {
        HookWork::Sync(Box::new(self))
    }
}

impl<P, H: AsyncHook<P> + 'static> HookOrAsyncHook<P, AsyncKind> for H {
    fn into_hook(self) -> HookWork<P> {
        HookWork::Async(Box::new(self))
    }
}
