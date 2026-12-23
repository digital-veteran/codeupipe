// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use crate::key_type::KeyType;
use crate::place::Place;

/// How a step uses a key: a read or a write with a type, or a use with no
/// type (`has`, `remove`, `.cloned()`, a write of an expression).
#[derive(Clone, Debug)]
pub struct KeyUse {
    pub key: String,
    /// The type that this use gives the key, when it gives one.
    pub key_type: Option<KeyType>,
    /// True for a `KeyPredicate` and in a step contract: it asks for a type, and
    /// does not give the key one.
    pub asks: bool,
    pub step: String,
    pub place: Place,
}
