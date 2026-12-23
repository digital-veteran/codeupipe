/// The marker of a sync step. It only tells the compiler which trait a step
/// implements, so that one `add_filter` takes both kinds.
pub struct SyncKind;

/// The marker of an async step.
pub struct AsyncKind;
