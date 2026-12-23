// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use std::fmt;

/// The types of a Payload value, for a `KeyPredicate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType {
    Null,
    Bool,
    Number,
    String,
    List,
    Map,
}

/// The name that every runtime gives it: `number`.
// cup: allow-plain the framework itself: a primitive is made of this
impl fmt::Display for KeyType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            KeyType::Null => "null",
            KeyType::Bool => "bool",
            KeyType::Number => "number",
            KeyType::String => "string",
            KeyType::List => "list",
            KeyType::Map => "map",
        })
    }
}
