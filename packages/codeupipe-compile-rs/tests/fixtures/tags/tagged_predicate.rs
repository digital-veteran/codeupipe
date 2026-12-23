// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Payload, Predicate};

/// True when the caller gave an owner, also a null one.
pub struct TaggedPredicate;

impl Predicate for TaggedPredicate {
    fn test(&self, payload: &Payload) -> bool {
        payload.has("owner")
    }
}
