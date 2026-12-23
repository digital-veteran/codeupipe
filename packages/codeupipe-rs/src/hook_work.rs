// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use crate::async_hook::AsyncHook;
use crate::hook::Hook;

/// What a Hook of a pipeline runs.
pub enum HookWork<P> {
    Sync(Box<dyn Hook<P>>),
    Async(Box<dyn AsyncHook<P>>),
}
