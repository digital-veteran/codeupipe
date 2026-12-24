// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use std::collections::HashMap;

use proc_macro2::Span;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Expr, ImplItem, ItemImpl, Lit, Member, Stmt, Token};

use crate::contract::{Condition, Contract, KeyTest};
use crate::place::Place;
use crate::refusal::Refusal;
use crate::step::{Role, Step};

const FIX: &str =
    "Write it as vec![Box::new(KeyPredicate::new(..)), Box::new(T { .. })], and nothing else";
const TYPES: [&str; 6] = ["Null", "Bool", "Number", "String", "List", "Map"];

/// Makes the Step of a condition that is a Predicate of the project.
pub(crate) type MakePredicate<'a> = &'a dyn Fn(&Expr) -> Result<Step, Refusal>;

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
            contract: Contract::default(),
            key_test: Some(self),
            asynchronous: false,
            place,
        }
    }
}

/// The conditions in the list that `requires` or `ensures` gives.
// cup: allow-plain a part of ResolvePipelineFilter: it reads one method
fn conditions(
    path: &str,
    func: &syn::ImplItemFn,
    predicate: MakePredicate<'_>,
) -> Result<Vec<Condition>, Refusal> {
    let side = &func.sig.ident;
    let refuse = |span: Span| {
        Refusal::new(
            Place::of(path, span),
            format!("`{side}` is not a list that is written there"),
            FIX,
        )
    };
    let [Stmt::Expr(list, None)] = func.block.stmts.as_slice() else {
        return Err(refuse(func.block.span()));
    };
    let items: Vec<Expr> = match list {
        Expr::Macro(mac) if mac.mac.path.is_ident("vec") => mac
            .mac
            .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
            .map_err(|_| refuse(list.span()))?
            .into_iter()
            .collect(),
        Expr::Call(call)
            if call.args.is_empty()
                && matches!(&*call.func, Expr::Path(p) if matches!(names(&p.path).as_slice(), [.., owner, new] if (owner == "Vec" || owner == "Conditions") && new == "new")) =>
        {
            Vec::new()
        }
        _ => return Err(refuse(list.span())),
    };
    let mut uses: HashMap<String, usize> = HashMap::new();
    let mut found = Vec::new();
    for item in &items {
        let boxed = match item {
            Expr::Call(call)
                if call.args.len() == 1
                    && matches!(&*call.func, Expr::Path(p) if names(&p.path) == ["Box", "new"]) =>
            {
                &call.args[0]
            }
            _ => {
                return Err(Refusal::new(
                    Place::of(path, item.span()),
                    format!("A condition of `{side}` that is not Box::new(..)"),
                    FIX,
                ))
            }
        };
        let step = predicate(boxed)?;
        let name = match &step.key_test {
            Some(test) => test.name(),
            None => {
                let count = uses.entry(step.type_name.clone()).or_insert(0);
                *count += 1;
                match *count {
                    1 => step.type_name.clone(),
                    n => format!("{}#{n}", step.type_name),
                }
            }
        };
        found.push(Condition {
            name,
            predicate: step,
        });
    }
    Ok(found)
}

/// The step contract in `impl Filter for T`, `impl Tap for T` or
/// `impl NamedPipeline for T`. A list that the compiler cannot read is
/// refused: a check is never left out.
// cup: allow-plain a part of ResolvePipelineFilter: it reads the two methods of a step
pub(crate) fn read_contract(
    path: &str,
    imp: &ItemImpl,
    predicate: MakePredicate<'_>,
) -> Result<Contract, Refusal> {
    let side = |name: &str| {
        let func = imp.items.iter().find_map(|item| match item {
            ImplItem::Fn(func) if func.sig.ident == name => Some(func),
            _ => None,
        });
        func.map_or_else(|| Ok(Vec::new()), |func| conditions(path, func, predicate))
    };
    // A method that a macro writes is not seen, so it cannot be compiled.
    if let Some(mac) = imp.items.iter().find_map(|item| match item {
        ImplItem::Macro(mac) => Some(mac),
        _ => None,
    }) {
        return Err(Refusal::new(
            Place::of(path, mac.span()),
            "A macro in the impl of a step",
            "Write its methods there: one of them could be a step contract",
        ));
    }
    Ok(Contract {
        requires: side("requires")?,
        ensures: side("ensures")?,
    })
}
