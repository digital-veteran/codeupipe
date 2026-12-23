// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{Expr, Member, Token};

/// Makes each write of a borrowed key own what it writes: `payload.k = Some(v)`
/// becomes `payload.k = Some(Cow::Owned(v))`. The field of a text key, or of a
/// key that is any value, borrows the caller's until a step writes it, so a
/// read of an any-value field goes through the borrow too.
pub struct TextWriteRewriter<'a> {
    /// The name of the parameter of the step, and of each copy of it.
    pub payloads: Vec<String>,
    /// The fields of the text keys.
    pub fields: &'a [String],
    /// The fields of the keys that are any value.
    pub values: &'a [String],
}

// cup: allow-plain the rewrite of a step function: a walk of its syntax tree, called by BorrowTextFilter
impl TextWriteRewriter<'_> {
    /// True for `payload.k`, with `k` one of `fields`.
    fn is_field(&self, expr: &Expr, fields: &[String]) -> bool {
        let Expr::Field(field) = expr else {
            return false;
        };
        let Member::Named(name) = &field.member else {
            return false;
        };
        matches!(&*field.base, Expr::Path(path) if self.payloads.iter().any(|name| path.path.is_ident(name)))
            && fields.iter().any(|known| name == known)
    }
}

// cup: allow-plain the rewrite of a step function: a walk of its syntax tree, called by BorrowTextFilter
impl VisitMut for TextWriteRewriter<'_> {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if let Expr::Assign(assign) = expr {
            if self.is_field(&assign.left, self.fields) || self.is_field(&assign.left, self.values)
            {
                // PayloadRewriter writes a key as `Some(..)`, and removes it as `None`.
                if let Expr::Call(some) = &mut *assign.right {
                    if let Some(value) = some.args.first_mut() {
                        self.visit_expr_mut(value);
                        let written = value.clone();
                        *value = syn::parse_quote!(::std::borrow::Cow::Owned(#written));
                    }
                }
                return;
            }
        }
        if let Expr::MethodCall(call) = expr {
            if call.args.is_empty() && self.is_field(&call.receiver, self.values) {
                let field = call.receiver.clone();
                if call.method == "as_ref" {
                    *expr = syn::parse_quote!(#field.as_deref());
                    return;
                }
                if call.method == "clone" {
                    *expr = syn::parse_quote!(#field.as_deref().cloned());
                    return;
                }
            }
        }
        visit_mut::visit_expr_mut(self, expr);
    }

    /// The arguments of a macro such as format! are code too.
    fn visit_macro_mut(&mut self, mac: &mut syn::Macro) {
        if let Ok(mut args) = mac.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
            for arg in args.iter_mut() {
                self.visit_expr_mut(arg);
            }
            mac.tokens = args.to_token_stream();
        }
    }
}
