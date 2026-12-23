// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use std::fmt;

use crate::condition_name::ConditionName;
use crate::key_type::KeyType;
use crate::payload::Payload;
use crate::predicate::Predicate;
use crate::value::Value;

/// KeyPredicate: true when the Payload has `key` and its value has the type
/// `key_type`. With `None` the key is only there, also with a null value.
///
/// ```
/// use codeupipe::{KeyPredicate, KeyType, Map, Payload, Predicate};
///
/// let payload = Payload::from_map(Map::from([("price", 100)]));
/// assert!(KeyPredicate::new("price", KeyType::Number).test(&payload));
/// assert!(KeyPredicate::new("price", None).test(&payload));
/// assert!(!KeyPredicate::new("price", KeyType::String).test(&payload));
/// ```
///
/// The one Predicate that the library has. A tool can read which key it is
/// about, which it cannot do for a Predicate of your own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyPredicate {
    pub key: String,
    pub key_type: Option<KeyType>,
}

impl KeyPredicate {
    pub fn new(key: impl Into<String>, key_type: impl Into<Option<KeyType>>) -> Self {
        KeyPredicate {
            key: key.into(),
            key_type: key_type.into(),
        }
    }
}

impl Predicate for KeyPredicate {
    fn test(&self, payload: &Payload) -> bool {
        let Some(value) = payload.get(&self.key) else {
            return false;
        };
        match self.key_type {
            None => true,
            Some(KeyType::Null) => matches!(value, Value::Null),
            Some(KeyType::Bool) => matches!(value, Value::Bool(_)),
            Some(KeyType::Number) => matches!(value, Value::Number(_)),
            Some(KeyType::String) => matches!(value, Value::String(_)),
            Some(KeyType::List) => matches!(value, Value::List(_)),
            Some(KeyType::Map) => matches!(value, Value::Map(_)),
        }
    }

    fn condition_name(&self) -> ConditionName {
        ConditionName::Whole(self.to_string())
    }
}

/// `KeyPredicate(price, number)`, as an error names it.
impl fmt::Display for KeyPredicate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.key_type {
            None => write!(f, "KeyPredicate({})", self.key),
            Some(key_type) => write!(f, "KeyPredicate({}, {key_type})", self.key),
        }
    }
}
