// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use proc_macro2::TokenStream;
use quote::quote;

/// The type of a key in the compiled struct: a number (`f64`), true or
/// false (`bool`), text (`String`), or any value (`Value`: null, a list, a
/// map, or a key whose type the code does not show). Each field is an
/// `Option`, because a Payload can lack a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType {
    Number,
    Bool,
    Text,
    Any,
}

// cup: allow-plain a value of the compiler: its name in a message, and its type in Rust
impl KeyType {
    pub fn name(self) -> &'static str {
        match self {
            KeyType::Number => "a number",
            KeyType::Bool => "true or false",
            KeyType::Text => "text",
            KeyType::Any => "any value",
        }
    }

    pub fn rust(self) -> TokenStream {
        match self {
            KeyType::Number => quote!(f64),
            KeyType::Bool => quote!(bool),
            KeyType::Text => quote!(String),
            KeyType::Any => quote!(Value),
        }
    }
}
