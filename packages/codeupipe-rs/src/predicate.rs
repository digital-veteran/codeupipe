// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use crate::payload::Payload;

/// Predicate: asks a yes-or-no question about the data.
///
/// A Predicate is a type. Its settings (a threshold, a flag) are on the
/// instance. It reads the Payload and does not write to it.
pub trait Predicate<P = Payload>: Send + Sync {
    fn test(&self, payload: &P) -> bool;
}
