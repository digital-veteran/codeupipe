// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::{Expr, Lit, Member};

use crate::place::Place;
use crate::refusal::Refusal;
use crate::step::{Role, Step};

/// What a `KeyPredicate` asks: is the key there, with this type
/// (`KeyType::Number` is `Number`)?
#[derive(Clone)]
pub struct KeyTest {
    pub key: String,
    pub key_type: Option<String>,
}

const FIX: &str =
    "Write KeyPredicate::new(key, KeyType::Number), or KeyType::Number as another type";
const TYPES: [&str; 6] = ["Null", "Bool", "Number", "String", "List", "Map"];

fn names(path: &syn::Path) -> Vec<String> {
    path.segments.iter().map(|s| s.ident.to_string()).collect()
}

/// A setting or a literal behind `&`, `.clone()`, `.to_string()`,
/// `String::from(..)`: `self.key` gives the literal that the pipeline gave.
/// Another expression stays as it is.
// cup: allow-plain a part of ResolvePipelineFilter: it reads one argument
pub(crate) fn plain_value(expr: &Expr, settings: &[(String, Expr)]) -> Expr {
    let inner = match expr {
        Expr::Reference(reference) if reference.mutability.is_none() => &*reference.expr,
        Expr::Paren(paren) => &*paren.expr,
        Expr::MethodCall(call)
            if call.args.is_empty()
                && ["clone", "to_string", "to_owned", "as_str"]
                    .contains(&call.method.to_string().as_str()) =>
        {
            &*call.receiver
        }
        Expr::Call(call)
            if call.args.len() == 1
                && matches!(&*call.func, Expr::Path(p) if names(&p.path) == ["String", "from"]) =>
        {
            &call.args[0]
        }
        Expr::Field(field) => {
            let known = match (&*field.base, &field.member) {
                (Expr::Path(base), Member::Named(name)) if base.path.is_ident("self") => {
                    settings.iter().find(|(setting, _)| name == setting)
                }
                _ => None,
            };
            // A String setting is kept as String::from(literal).
            return known.map_or_else(|| expr.clone(), |(_, value)| plain_value(value, &[]));
        }
        _ => return expr.clone(),
    };
    let found = plain_value(inner, settings);
    let text = matches!(&found, Expr::Lit(lit) if matches!(lit.lit, Lit::Str(_)));
    // `5.to_string()` is text, and not the number 5.
    let changes = matches!(expr, Expr::MethodCall(call) if call.method != "clone");
    if text || (!changes && !matches!(expr, Expr::Call(_))) {
        found
    } else {
        expr.clone()
    }
}

/// `KeyPredicate::new("price", KeyType::Number)` to a test of the key. `None`
/// when `expr` is another Predicate.
// cup: allow-plain a part of ResolvePipelineFilter: it reads one Predicate
pub(crate) fn key_test(
    path: &str,
    expr: &Expr,
    settings: &[(String, Expr)],
) -> Option<Result<KeyTest, Refusal>> {
    let Expr::Call(call) = expr else { return None };
    let Expr::Path(func) = &*call.func else {
        return None;
    };
    if !names(&func.path).ends_with(&["KeyPredicate".to_string(), "new".to_string()]) {
        return None;
    }
    let refuse = |span: Span, what: &str, fix: &str| {
        Some(Err(Refusal::new(Place::of(path, span), what, fix)))
    };
    let args: Vec<&Expr> = call.args.iter().collect();
    let [key, key_type] = args.as_slice() else {
        return refuse(call.span(), "KeyPredicate::new takes a key and a type", FIX);
    };
    let Expr::Lit(syn::ExprLit {
        lit: Lit::Str(key), ..
    }) = plain_value(key, settings)
    else {
        return refuse(
            key.span(),
            "A KeyPredicate whose key is not text in the code",
            "Write the key, or give it as a setting that the pipeline gives as text",
        );
    };
    let inner = match key_type {
        Expr::Call(some)
            if some.args.len() == 1
                && matches!(&*some.func, Expr::Path(p) if p.path.is_ident("Some")) =>
        {
            &some.args[0]
        }
        other => other,
    };
    let key_type = match inner {
        Expr::Path(p) if p.path.is_ident("None") => None,
        Expr::Path(p) => match names(&p.path).as_slice() {
            [.., owner, name] if owner == "KeyType" && TYPES.contains(&name.as_str()) => {
                Some(name.clone())
            }
            _ => {
                return refuse(
                    inner.span(),
                    "A KeyPredicate whose type is not written there",
                    "Write KeyType::Number, another KeyType, or None",
                )
            }
        },
        _ => {
            return refuse(
                inner.span(),
                "A KeyPredicate whose type is not written there",
                "Write KeyType::Number, another KeyType, or None",
            )
        }
    };
    Some(Ok(KeyTest {
        key: key.value(),
        key_type,
    }))
}

// cup: allow-plain a value of the compiler: a KeyPredicate as a step
impl KeyTest {
    /// `KeyPredicate(price, number)`, as the live run names it.
    pub(crate) fn name(&self) -> String {
        match &self.key_type {
            None => format!("KeyPredicate({})", self.key),
            Some(key_type) => {
                format!("KeyPredicate({}, {})", self.key, key_type.to_lowercase())
            }
        }
    }

    pub(crate) fn step(self, place: Place) -> Step {
        Step {
            role: Role::Predicate,
            type_name: "KeyPredicate".to_string(),
            settings: Vec::new(),
            key_test: Some(self),
            asynchronous: false,
            place,
        }
    }
}
