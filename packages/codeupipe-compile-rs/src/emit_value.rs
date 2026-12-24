// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use proc_macro2::{TokenStream, TokenTree};
use quote::{quote, ToTokens};

use crate::compile_run::CompileRun;
use crate::key_type::KeyType;

/// Whether the code names `Value` or `Map`.
// cup: allow-plain a part of the emit step: a walk of the tokens of a function
fn names_value(tokens: TokenStream) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Ident(ident) => ident == "Value" || ident == "Map",
        TokenTree::Group(group) => names_value(group.stream()),
        _ => false,
    })
}

/// `Value` and `Map` for a module that needs them, with the names and the
/// behavior of those of codeupipe; nothing for a module that does not.
// cup: allow-plain a part of the emit step: the text of two types
pub(crate) fn value_support(run: &CompileRun) -> TokenStream {
    let needed = run.snapshot
        || run.keys.iter().any(|(_, _, ty)| *ty == KeyType::Any)
        || run
            .functions
            .iter()
            .any(|lowered| names_value(lowered.item.to_token_stream()));
    if !needed {
        return TokenStream::new();
    }
    quote! {
        #[doc = " A value of any shape, as JSON has."]
        #[allow(dead_code)]
        #[derive(Clone, Default, PartialEq)]
        pub enum Value {
            #[default]
            Null,
            Bool(bool),
            Number(f64),
            String(String),
            List(Vec<Value>),
            Map(Map),
        }

        #[doc = " A map that keeps the order of its keys."]
        #[allow(dead_code)]
        #[derive(Clone, Default, PartialEq)]
        pub struct Map {
            entries: Vec<(String, Value)>,
        }

        #[allow(dead_code)]
        impl Map {
            pub fn new() -> Self {
                Map::default()
            }
            pub fn len(&self) -> usize {
                self.entries.len()
            }
            pub fn is_empty(&self) -> bool {
                self.entries.is_empty()
            }
            pub fn get(&self, key: &str) -> Option<&Value> {
                self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
            }
            pub fn contains_key(&self, key: &str) -> bool {
                self.get(key).is_some()
            }
            pub fn insert(&mut self, key: impl AsRef<str>, value: impl Into<Value>) {
                let key = key.as_ref();
                match self.entries.iter_mut().find(|(k, _)| k == key) {
                    Some(entry) => entry.1 = value.into(),
                    None => self.entries.push((key.to_string(), value.into())),
                }
            }
            pub fn keys(&self) -> impl Iterator<Item = &str> {
                self.entries.iter().map(|(k, _)| k.as_str())
            }
            pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
                self.entries.iter().map(|(k, v)| (k.as_str(), v))
            }
        }

        impl<K: AsRef<str>, V: Into<Value>, const N: usize> From<[(K, V); N]> for Map {
            fn from(pairs: [(K, V); N]) -> Self {
                let mut map = Map::new();
                for (key, value) in pairs {
                    map.insert(key, value);
                }
                map
            }
        }

        #[allow(dead_code)]
        impl Value {
            pub fn is_null(&self) -> bool {
                matches!(self, Value::Null)
            }
            pub fn as_bool(&self) -> Option<bool> {
                match self {
                    Value::Bool(v) => Some(*v),
                    _ => None,
                }
            }
            pub fn as_f64(&self) -> Option<f64> {
                match self {
                    Value::Number(v) => Some(*v),
                    _ => None,
                }
            }
            pub fn as_str(&self) -> Option<&str> {
                match self {
                    Value::String(v) => Some(v),
                    _ => None,
                }
            }
            pub fn as_list(&self) -> Option<&[Value]> {
                match self {
                    Value::List(v) => Some(v),
                    _ => None,
                }
            }
            pub fn as_map(&self) -> Option<&Map> {
                match self {
                    Value::Map(v) => Some(v),
                    _ => None,
                }
            }
        }

        #[doc = " Printed as JSON is, as codeupipe prints it."]
        impl std::fmt::Debug for Value {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    Value::Null => f.write_str("null"),
                    Value::Bool(value) => write!(f, "{value}"),
                    Value::Number(value) if value.fract() == 0.0 && value.abs() < 1e15 => {
                        write!(f, "{}", *value as i64)
                    }
                    Value::Number(value) => write!(f, "{value}"),
                    Value::String(value) => write!(f, "{value:?}"),
                    Value::List(values) => f.debug_list().entries(values).finish(),
                    Value::Map(map) => write!(f, "{map:?}"),
                }
            }
        }

        impl std::fmt::Debug for Map {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_map().entries(self.iter()).finish()
            }
        }

        impl From<bool> for Value {
            fn from(v: bool) -> Self {
                Value::Bool(v)
            }
        }
        impl From<f64> for Value {
            fn from(v: f64) -> Self {
                Value::Number(v)
            }
        }
        impl From<f32> for Value {
            fn from(v: f32) -> Self {
                Value::Number(v.into())
            }
        }
        impl From<i8> for Value {
            fn from(v: i8) -> Self {
                Value::Number(v.into())
            }
        }
        impl From<i16> for Value {
            fn from(v: i16) -> Self {
                Value::Number(v.into())
            }
        }
        impl From<i32> for Value {
            fn from(v: i32) -> Self {
                Value::Number(v.into())
            }
        }
        impl From<u8> for Value {
            fn from(v: u8) -> Self {
                Value::Number(v.into())
            }
        }
        impl From<u16> for Value {
            fn from(v: u16) -> Self {
                Value::Number(v.into())
            }
        }
        impl From<u32> for Value {
            fn from(v: u32) -> Self {
                Value::Number(v.into())
            }
        }
        impl From<i64> for Value {
            fn from(v: i64) -> Self {
                Value::Number(v as f64)
            }
        }
        impl From<isize> for Value {
            fn from(v: isize) -> Self {
                Value::Number(v as f64)
            }
        }
        impl From<u64> for Value {
            fn from(v: u64) -> Self {
                Value::Number(v as f64)
            }
        }
        impl From<usize> for Value {
            fn from(v: usize) -> Self {
                Value::Number(v as f64)
            }
        }
        impl From<&str> for Value {
            fn from(v: &str) -> Self {
                Value::String(v.to_string())
            }
        }
        impl From<String> for Value {
            fn from(v: String) -> Self {
                Value::String(v)
            }
        }
        impl From<Vec<Value>> for Value {
            fn from(v: Vec<Value>) -> Self {
                Value::List(v)
            }
        }
        impl From<Map> for Value {
            fn from(v: Map) -> Self {
                Value::Map(v)
            }
        }
        impl<T: Into<Value>> From<Option<T>> for Value {
            fn from(v: Option<T>) -> Self {
                v.map_or(Value::Null, Into::into)
            }
        }
    }
}
