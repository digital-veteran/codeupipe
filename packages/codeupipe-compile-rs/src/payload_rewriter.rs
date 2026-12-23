// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use proc_macro2::{TokenStream, TokenTree};
use quote::{format_ident, ToTokens};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit_mut::{self, VisitMut};
use syn::{Expr, Lit, Member, Token};

use crate::key_type::KeyType;
use crate::key_use::KeyUse;
use crate::place::Place;
use crate::refusal::Refusal;

const USE_ONLY: &str =
    "Use the Payload only through get(..).and_then(Value::as_...), get(..).cloned(), has, insert, remove, merge, copy and to_dict";

/// Rewrites the body of a step for the compiled struct: a key of the Payload
/// becomes a field, and `self.setting` becomes the literal that the pipeline
/// gave it. A `String` setting is made once, by a function of its own, and
/// not at each run. Each other use of the Payload, of `self` or of `Value`
/// is refused.
pub struct PayloadRewriter<'a> {
    pub path: &'a str,
    pub step: &'a str,
    /// The name of the compiled function of the step.
    pub function: &'a str,
    /// The name of the Payload parameter of the step.
    pub payload: String,
    /// The names that hold a copy of the Payload, in the block that is read.
    pub copies: Vec<String>,
    /// Each name that held a copy, at any place in the step.
    pub copied: Vec<String>,
    /// True when the step takes the Payload as a map: `to_dict()`.
    pub snapshot: bool,
    /// True when the step merges a copy into a Payload.
    pub merges: bool,
    pub settings: &'a [(String, Expr)],
    pub writes: bool,
    /// Each key with the type that the uses gave it, for the second pass. Empty in the first one.
    pub keys: &'a [(String, String, KeyType)],
    pub uses: Vec<KeyUse>,
    /// The function of each `String` setting that the step uses.
    pub constants: Vec<syn::ItemFn>,
    /// True while the rewriter reads a key: a setting is then its literal.
    pub in_key: bool,
    pub refusal: Option<Refusal>,
}

// cup: allow-plain the rewrite of a step body: a walk of its syntax tree, called by LowerStepsFilter
impl PayloadRewriter<'_> {
    /// The field of the compiled struct for a key: the key when it is a name in
    /// Rust, or the key with each other character made `_`.
    pub fn field_of(key: &str) -> String {
        let mut field: String = key
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        if field.is_empty()
            || field.starts_with(|c: char| c.is_ascii_digit())
            || syn::parse_str::<syn::Ident>(&field).is_err()
        {
            field = format!("key_{field}");
        }
        field
    }

    /// The type of a value that a step writes, when the code shows it.
    fn written_type(expr: &Expr) -> Option<KeyType> {
        match expr {
            Expr::Lit(lit) => match lit.lit {
                Lit::Float(_) | Lit::Int(_) => Some(KeyType::Number),
                Lit::Bool(_) => Some(KeyType::Bool),
                Lit::Str(_) => Some(KeyType::Text),
                _ => None,
            },
            Expr::Unary(unary) => {
                Self::written_type(&unary.expr).filter(|ty| *ty == KeyType::Number)
            }
            Expr::Paren(paren) => Self::written_type(&paren.expr),
            Expr::Macro(mac) if mac.mac.path.is_ident("format") => Some(KeyType::Text),
            Expr::Call(call) if matches!(&*call.func, Expr::Path(p) if p.path.segments.len() == 2 && p.path.segments[0].ident == "String") => {
                Some(KeyType::Text)
            }
            Expr::MethodCall(call)
                if ["to_string", "to_owned", "to_lowercase", "to_uppercase"]
                    .contains(&call.method.to_string().as_str()) =>
            {
                Some(KeyType::Text)
            }
            Expr::Binary(binary)
                if matches!(
                    binary.op,
                    syn::BinOp::Eq(_)
                        | syn::BinOp::Ne(_)
                        | syn::BinOp::Lt(_)
                        | syn::BinOp::Le(_)
                        | syn::BinOp::Gt(_)
                        | syn::BinOp::Ge(_)
                        | syn::BinOp::And(_)
                        | syn::BinOp::Or(_)
                ) =>
            {
                Some(KeyType::Bool)
            }
            // `payload.has(..)` is rewritten to this before it is typed.
            Expr::MethodCall(call) if call.method == "is_some" || call.method == "is_none" => {
                Some(KeyType::Bool)
            }
            Expr::Macro(mac) if mac.mac.path.is_ident("vec") => Some(KeyType::Any),
            Expr::MethodCall(call) if call.method == "to_dict" => Some(KeyType::Any),
            Expr::Call(call) if matches!(&*call.func, Expr::Path(p) if p.path.segments.len() == 2 && p.path.segments[0].ident == "Value") => {
                Some(KeyType::Any)
            }
            Expr::Path(path)
                if path.path.segments.len() == 2 && path.path.segments[0].ident == "Value" =>
            {
                Some(KeyType::Any)
            }
            _ => None,
        }
    }

    /// The type that `Value::as_f64`, `Value::as_bool` or `Value::as_str` reads, from `.and_then(..)`.
    fn read_type(arg: &Expr) -> Option<KeyType> {
        let name = match arg {
            Expr::Path(path)
                if path.path.segments.len() == 2 && path.path.segments[0].ident == "Value" =>
            {
                path.path.segments[1].ident.to_string()
            }
            Expr::Closure(closure) if closure.inputs.len() == 1 => match &*closure.body {
                Expr::MethodCall(call) if call.args.is_empty() => call.method.to_string(),
                _ => return None,
            },
            _ => return None,
        };
        match name.as_str() {
            "as_f64" => Some(KeyType::Number),
            "as_bool" => Some(KeyType::Bool),
            "as_str" => Some(KeyType::Text),
            "as_list" | "as_map" => Some(KeyType::Any),
            _ => None,
        }
    }

    fn is_self(expr: &Expr) -> bool {
        matches!(expr, Expr::Path(path) if path.path.is_ident("self"))
    }

    fn refuse(&mut self, span: proc_macro2::Span, what: impl Into<String>, fix: &str) {
        if self.refusal.is_none() {
            self.refusal = Some(Refusal::new(Place::of(self.path, span), what, fix));
        }
    }

    /// The name, when `expr` is the Payload parameter or a copy of it.
    fn payload_name(&self, expr: &Expr) -> Option<syn::Ident> {
        let Expr::Path(path) = expr else { return None };
        let name = path.path.get_ident()?;
        (name == &self.payload || self.copies.iter().any(|copy| name == copy)).then(|| name.clone())
    }

    fn is_payload(&self, expr: &Expr) -> bool {
        self.payload_name(expr).is_some()
    }

    fn record(&mut self, key: &str, key_type: Option<KeyType>, span: proc_macro2::Span) {
        self.uses.push(KeyUse {
            key: key.to_string(),
            key_type,
            asks: false,
            step: self.step.to_string(),
            place: Place::of(self.path, span),
        });
    }

    /// The value of a setting in the function: its literal, or for a `String` setting
    /// (`String::from(literal)`), the `String` that a function of its own makes once.
    fn setting(&mut self, name: &str, value: &Expr) -> Expr {
        let is_text = matches!(value, Expr::Call(call) if matches!(&*call.func, Expr::Path(p) if p.path.segments.len() == 2 && p.path.segments[0].ident == "String"));
        if self.in_key || !is_text {
            return value.clone();
        }
        let function = format_ident!("{}_{}", self.function, name);
        if !self.constants.iter().any(|made| made.sig.ident == function) {
            let doc = format!(
                " The setting `{name}` of {}, made once and not at each run.",
                self.step
            );
            self.constants.push(syn::parse_quote! {
                #[doc = #doc]
                fn #function() -> &'static String {
                    static VALUE: ::std::sync::OnceLock<String> = ::std::sync::OnceLock::new();
                    VALUE.get_or_init(|| #value)
                }
            });
        }
        // A place of type String, as `self.text` is: each use of it is the same.
        syn::parse_quote!((*#function()))
    }

    /// The text of a key: a literal, perhaps behind `&`, `.to_string()`, `String::from(..)`. Settings are put in first.
    fn key_of(&mut self, arg: &Expr) -> Option<String> {
        let mut arg = arg.clone();
        let in_key = std::mem::replace(&mut self.in_key, true);
        self.visit_expr_mut(&mut arg);
        self.in_key = in_key;
        let mut at = &arg;
        loop {
            match at {
                Expr::Lit(lit) => {
                    if let Lit::Str(text) = &lit.lit {
                        return Some(text.value());
                    }
                    break;
                }
                Expr::Reference(reference) => at = &reference.expr,
                Expr::Paren(paren) => at = &paren.expr,
                Expr::MethodCall(call)
                    if call.args.is_empty()
                        && ["to_string", "as_str", "as_ref", "to_owned", "into", "clone"]
                            .contains(&call.method.to_string().as_str()) =>
                {
                    at = &call.receiver
                }
                Expr::Call(call)
                    if call.args.len() == 1
                        && matches!(&*call.func, Expr::Path(p) if p.path.segments.len() == 2 && p.path.segments[0].ident == "String") =>
                {
                    at = &call.args[0]
                }
                _ => break,
            }
        }
        self.refuse(
            arg.span(),
            "A key that is not text in the code",
            "Write the key as text in the step, or as a setting that the pipeline gives as text",
        );
        None
    }

    /// The key of `payload.get(K)`.
    fn get_key(&mut self, expr: &Expr) -> Option<(syn::Ident, String, proc_macro2::Span)> {
        let Expr::MethodCall(get) = expr else {
            return None;
        };
        if get.method != "get" || get.args.len() != 1 {
            return None;
        }
        let name = self.payload_name(&get.receiver)?;
        Some((name, self.key_of(&get.args[0])?, get.span()))
    }

    fn type_of(&self, key: &str) -> Option<KeyType> {
        self.keys
            .iter()
            .find(|(known, ..)| known == key)
            .map(|(_, _, key_type)| *key_type)
    }

    /// `payload.get(K).and_then(Value::as_x)` and `payload.get(K).cloned()` to the field, or None.
    fn typed_read(&mut self, expr: &Expr) -> Option<Expr> {
        let Expr::MethodCall(outer) = expr else {
            return None;
        };
        let cloned = outer.method == "cloned" && outer.args.is_empty();
        if !cloned && (outer.method != "and_then" || outer.args.len() != 1) {
            return None;
        }
        let read = if cloned {
            None
        } else {
            Some(Self::read_type(&outer.args[0])?)
        };
        let (payload, key, span) = self.get_key(&outer.receiver)?;
        self.record(&key, read, span);
        let field = format_ident!("{}", Self::field_of(&key));
        let known = self.type_of(&key);
        Some(match (read, known) {
            (None, Some(KeyType::Any) | None) => syn::parse_quote!(#payload.#field.clone()),
            (None, Some(KeyType::Text)) => {
                syn::parse_quote!(#payload.#field.as_deref().map(Value::from))
            }
            (None, Some(_)) => syn::parse_quote!(#payload.#field.map(Value::from)),
            (Some(_), Some(KeyType::Any)) => {
                let reader = &outer.args[0];
                syn::parse_quote!(#payload.#field.as_ref().and_then(#reader))
            }
            (Some(KeyType::Text), _) => syn::parse_quote!(#payload.#field.as_deref()),
            (Some(_), _) => syn::parse_quote!(#payload.#field),
        })
    }

    /// A method of the Payload: has, insert or remove. `expr` is the call.
    fn payload_call(&mut self, expr: &mut Expr) {
        let Expr::MethodCall(call) = expr else { return };
        let method = call.method.to_string();
        let span = call.span();
        let Some(payload) = self.payload_name(&call.receiver) else {
            return;
        };
        let read_only = !self.writes && payload == self.payload.as_str();
        match (method.as_str(), call.args.len()) {
            ("has", 1) => {
                let Some(key) = self.key_of(&call.args[0]) else { return };
                self.record(&key, None, span);
                let field = format_ident!("{}", Self::field_of(&key));
                *expr = syn::parse_quote!(#payload.#field.is_some());
            }
            ("insert" | "remove" | "merge", _) if read_only => {
                self.refuse(span, format!("`{}.{method}(..)` in a step that only reads", self.payload), "Only a Filter writes");
            }
            // The compiled struct has a to_dict of its own.
            ("to_dict", 0) => self.snapshot = true,
            ("copy", 0) => self.refuse(span, "A copy of the Payload that is not kept in a name", "Write let copy = payload.copy();"),
            ("merge", 1) => {
                let arg = call.args[0].clone();
                if let Some(merged) = self.merge(&payload, &arg, span) {
                    *expr = merged;
                }
            }
            ("insert", 2) => {
                let Some(key) = self.key_of(&call.args[0]) else { return };
                let mut value = call.args[1].clone();
                self.visit_expr_mut(&mut value);
                let key_type = Self::written_type(&value);
                self.record(&key, key_type, span);
                let field = format_ident!("{}", Self::field_of(&key));
                *expr = syn::parse_quote!(#payload.#field = Some(::core::convert::Into::into(#value)));
            }
            ("remove", 1) => {
                let Some(key) = self.key_of(&call.args[0]) else { return };
                self.record(&key, None, span);
                let field = format_ident!("{}", Self::field_of(&key));
                *expr = syn::parse_quote!(#payload.#field = None);
            }
            ("get", _) => self.refuse(span, format!("A read with no type: `{}.get(..)`", self.payload), "Read a key with .and_then(Value::as_f64), .and_then(Value::as_bool), .and_then(Value::as_str) or .cloned()"),
            _ => {
                let shown = call.to_token_stream().to_string().replace(" . ", ".").replace(" (", "(").replace("( ", "(").replace(" )", ")");
                self.refuse(span, format!("`{shown}` is not in plain data"), USE_ONLY);
            }
        }
    }

    /// `payload.merge(&copy)` stays a call: the struct has a merge of its
    /// own. `payload.merge(&Payload::from_map(Map::from([..])))` becomes one
    /// write for each key, with every value made before the first write.
    fn merge(&mut self, payload: &syn::Ident, arg: &Expr, span: proc_macro2::Span) -> Option<Expr> {
        let fix = "Write payload.merge(&copy), or payload.merge(&Payload::from_map(Map::from([(key, value), ..])))";
        let Expr::Reference(reference) = arg else {
            self.refuse(span, "A merge of a Payload that the step did not make", fix);
            return None;
        };
        if self.payload_name(&reference.expr).is_some() {
            self.merges = true;
            return None;
        }
        let Some(pairs) = Self::literal_pairs(&reference.expr) else {
            self.refuse(span, "A merge of a Payload that the step did not make", fix);
            return None;
        };
        let mut values = Vec::new();
        let mut writes = Vec::new();
        for (at, (key, value)) in pairs.iter().enumerate() {
            let key = self.key_of(key)?;
            let mut value = value.clone();
            self.visit_expr_mut(&mut value);
            self.record(&key, Self::written_type(&value), span);
            let field = format_ident!("{}", Self::field_of(&key));
            let name = format_ident!("cup_value_{}", at);
            values.push(quote::quote!(let #name = #value;));
            writes.push(quote::quote!(#payload.#field = Some(::core::convert::Into::into(#name));));
        }
        Some(syn::parse_quote!({ #(#values)* #(#writes)* }))
    }

    /// The pairs of `Payload::from_map(Map::from([..]))`, of an empty map, or of `Payload::new()`.
    fn literal_pairs(expr: &Expr) -> Option<Vec<(Expr, Expr)>> {
        let is = |func: &Expr, ty: &str, name: &str| matches!(func, Expr::Path(p) if p.path.segments.len() == 2 && p.path.segments[0].ident == ty && p.path.segments[1].ident == name);
        let Expr::Call(payload) = expr else {
            return None;
        };
        if is(&payload.func, "Payload", "new") && payload.args.is_empty() {
            return Some(Vec::new());
        }
        if !is(&payload.func, "Payload", "from_map") || payload.args.len() != 1 {
            return None;
        }
        let Expr::Call(map) = &payload.args[0] else {
            return None;
        };
        if is(&map.func, "Map", "new") && map.args.is_empty() {
            return Some(Vec::new());
        }
        if !is(&map.func, "Map", "from") || map.args.len() != 1 {
            return None;
        }
        let Expr::Array(array) = &map.args[0] else {
            return None;
        };
        array
            .elems
            .iter()
            .map(|pair| match pair {
                Expr::Tuple(tuple) if tuple.elems.len() == 2 => {
                    Some((tuple.elems[0].clone(), tuple.elems[1].clone()))
                }
                _ => None,
            })
            .collect()
    }

    /// The name that `let name = payload.copy();` keeps, and the Payload that it copies.
    fn copy_of(&self, local: &syn::Local) -> Option<(syn::PatIdent, syn::Ident)> {
        let Expr::MethodCall(call) = &*local.init.as_ref()?.expr else {
            return None;
        };
        if call.method != "copy" || !call.args.is_empty() {
            return None;
        }
        let source = self.payload_name(&call.receiver)?;
        let pat = match &local.pat {
            syn::Pat::Type(typed) => &*typed.pat,
            pat => pat,
        };
        match pat {
            syn::Pat::Ident(name) => Some((name.clone(), source)),
            _ => None,
        }
    }

    /// The names that must not be left in the compiled function: the Payload and `self`.
    /// `Value` and `Map` stay: the module has its own when a step uses them.
    pub fn check_left(&mut self, tokens: TokenStream) {
        for tree in tokens {
            match tree {
                TokenTree::Ident(ident) if ident == self.payload.as_str() => {}
                TokenTree::Ident(ident) if ident == "self" => self.refuse(
                    ident.span(),
                    "`self` used in another way",
                    "Use self only to read a setting: self.field",
                ),
                TokenTree::Ident(ident) if ident == "Payload" => self.refuse(
                    ident.span(),
                    format!("`{ident}` used in another way"),
                    USE_ONLY,
                ),
                TokenTree::Group(group) => self.check_left(group.stream()),
                _ => {}
            }
        }
    }
}

// cup: allow-plain the rewrite of a step body: a walk of its syntax tree, called by LowerStepsFilter
impl VisitMut for PayloadRewriter<'_> {
    fn visit_block_mut(&mut self, block: &mut syn::Block) {
        let outer = self.copies.clone();
        visit_mut::visit_block_mut(self, block);
        self.copies = outer;
    }

    fn visit_local_mut(&mut self, local: &mut syn::Local) {
        if let Some((name, source)) = self.copy_of(local) {
            let text = name.ident.to_string();
            local.pat = syn::Pat::Ident(name);
            if let Some(init) = &mut local.init {
                *init.expr = syn::parse_quote!(#source.clone());
            }
            self.copied.push(text.clone());
            self.copies.push(text);
            return;
        }
        visit_mut::visit_local_mut(self, local);
        // A name that is bound again holds something else.
        if let syn::Pat::Ident(name) = &local.pat {
            self.copies.retain(|copy| name.ident != copy);
        }
    }

    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if self.refusal.is_some() {
            return;
        }
        if let Some(read) = self.typed_read(expr) {
            *expr = read;
            return;
        }
        match expr {
            Expr::Field(field) if Self::is_self(&field.base) => {
                let Member::Named(name) = &field.member else {
                    return;
                };
                match self.settings.iter().find(|(setting, _)| name == setting) {
                    Some((setting, value)) => *expr = self.setting(setting, value),
                    None => {
                        let span = field.span();
                        self.refuse(
                            span,
                            format!("`self.{name}` is not a setting that the pipeline gives"),
                            "Give each setting in the call that makes the step",
                        );
                    }
                }
                return;
            }
            Expr::MethodCall(call) if Self::is_self(&call.receiver) => {
                let span = call.span();
                let method = call.method.to_string();
                self.refuse(
                    span,
                    format!("A step that calls a method of its own: `self.{method}()`"),
                    "Put the code of the step in its method",
                );
                return;
            }
            Expr::MethodCall(call) if matches!(&*call.receiver, Expr::MethodCall(inner) if self.is_payload(&inner.receiver) && ["insert", "remove", "merge"].iter().any(|write| inner.method == write)) =>
            {
                let span = call.span();
                self.refuse(
                    span,
                    "A chain of writes on the Payload",
                    "Write one key in each statement",
                );
                return;
            }
            Expr::MethodCall(call) if self.is_payload(&call.receiver) => {
                self.payload_call(expr);
                return;
            }
            Expr::Path(_) if self.is_payload(expr) => {
                let span = expr.span();
                self.refuse(span, "The Payload given to other code", USE_ONLY);
                return;
            }
            _ => {}
        }
        visit_mut::visit_expr_mut(self, expr);
    }

    /// The arguments of a macro such as format! or println! are code too: they are read and rewritten.
    fn visit_macro_mut(&mut self, mac: &mut syn::Macro) {
        if self.refusal.is_some() {
            return;
        }
        match mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
            Ok(mut args) => {
                for arg in args.iter_mut() {
                    self.visit_expr_mut(arg);
                }
                mac.tokens = args.to_token_stream();
            }
            Err(_) => {
                let names = mac.tokens.to_string();
                if names
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| word == self.payload || word == "self")
                {
                    let span = mac.span();
                    self.refuse(
                        span,
                        "A macro whose code the compiler cannot read uses the Payload or self",
                        "Read the Payload into a name first, and give the name to the macro",
                    );
                }
            }
        }
    }
}
