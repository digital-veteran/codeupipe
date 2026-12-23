// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use crate::condition_name::ConditionName;
use crate::payload::Payload;
use crate::step_label::label_of;

/// Predicate: asks a yes-or-no question about the data.
///
/// A Predicate is a type. Its settings (a threshold, a flag) are on the
/// instance. It reads the Payload and does not write to it.
pub trait Predicate<P = Payload>: Send + Sync {
    fn test(&self, payload: &P) -> bool;

    /// The name of this Predicate in the error of a step contract. The
    /// library gives it: you do not implement this.
    #[doc(hidden)]
    fn condition_name(&self) -> ConditionName {
        ConditionName::Type(label_of::<Self>())
    }
}
