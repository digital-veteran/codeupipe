// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use syn::{BinOp, Block, Expr, Lit, Member, Pat, Stmt, Type, UnOp};

use crate::key_type::KeyType;
use crate::shape::Shape;

/// Reads the shape of an expression from the code of a step, with the names
/// that are bound at that place. It gives a shape only when the code shows it
/// for certain: with none, the key that is written is any value, which holds
/// each type as the Payload does.
#[derive(Clone)]
pub struct ShapeScope<'a> {
    pub settings: &'a [(String, Expr)],
    /// The names in the order in which they are bound; the last one counts.
    names: Vec<(String, Option<Shape>)>,
}

// cup: allow-plain a part of the lower step: a walk of an expression, called by PayloadRewriter
impl<'a> ShapeScope<'a> {
    pub fn new(settings: &'a [(String, Expr)]) -> Self {
        ShapeScope {
            settings,
            names: Vec::new(),
        }
    }

    /// The place to go back to with `leave`, at the end of a block.
    pub fn enter(&self) -> usize {
        self.names.len()
    }

    pub fn leave(&mut self, place: usize) {
        self.names.truncate(place);
    }

    /// Binds each name of a pattern that a value of `shape` is matched with.
    pub fn bind(&mut self, pat: &Pat, shape: Option<Shape>) {
        match pat {
            Pat::Ident(name) => {
                let bound = if name.subpat.is_none() {
                    shape.and_then(Shape::bound)
                } else {
                    None
                };
                self.names.push((name.ident.to_string(), bound));
                if let Some((_, inner)) = &name.subpat {
                    self.bind(inner, None);
                }
            }
            Pat::Type(typed) => self.bind(&typed.pat, Self::declared(&typed.ty)),
            Pat::Reference(reference) => self.bind(&reference.pat, shape),
            Pat::Paren(paren) => self.bind(&paren.pat, shape),
            Pat::TupleStruct(tuple) => {
                let holds = tuple.path.is_ident("Some") || tuple.path.is_ident("Ok");
                let inner = shape.filter(|_| holds).and_then(Shape::inner);
                for pat in &tuple.elems {
                    self.bind(pat, inner.clone());
                }
            }
            Pat::Tuple(tuple) => tuple.elems.iter().for_each(|pat| self.bind(pat, None)),
            Pat::Slice(slice) => slice.elems.iter().for_each(|pat| self.bind(pat, None)),
            Pat::Or(or) => or.cases.iter().for_each(|pat| self.bind(pat, None)),
            Pat::Struct(fields) => fields
                .fields
                .iter()
                .for_each(|field| self.bind(&field.pat, None)),
            _ => {}
        }
    }

    /// Binds the names of each `let` of a condition: `if let Some(x) = ..`.
    pub fn bind_condition(&mut self, cond: &Expr) {
        match cond {
            Expr::Let(binding) => {
                let shape = self.shape(&binding.expr);
                self.bind(&binding.pat, shape);
            }
            Expr::Binary(binary) => {
                self.bind_condition(&binary.left);
                self.bind_condition(&binary.right);
            }
            Expr::Paren(paren) => self.bind_condition(&paren.expr),
            _ => {}
        }
    }

    /// Binds the names of a `let` statement.
    pub fn bind_local(&mut self, local: &syn::Local) {
        let shape = local.init.as_ref().and_then(|init| self.shape(&init.expr));
        self.bind(&local.pat, shape);
    }

    /// The shape of a type that the code writes.
    fn declared(ty: &Type) -> Option<Shape> {
        match ty {
            Type::Reference(reference) => Self::declared(&reference.elem),
            Type::Paren(paren) => Self::declared(&paren.elem),
            Type::Path(path) => {
                let last = path.path.segments.last()?;
                match last.ident.to_string().as_str() {
                    "f64" | "f32" | "i32" | "u32" | "i16" | "u16" | "i8" | "u8" => {
                        Some(Shape::Number)
                    }
                    "bool" => Some(Shape::Bool),
                    "String" | "str" => Some(Shape::Text),
                    "Option" => match &last.arguments {
                        syn::PathArguments::AngleBracketed(args) => match args.args.first()? {
                            syn::GenericArgument::Type(ty) => Self::declared(ty).map(Shape::maybe),
                            _ => None,
                        },
                        _ => None,
                    },
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The type that `Value::as_f64`, `Value::as_bool` or `Value::as_str` reads, from `.and_then(..)`.
    pub fn read_type(arg: &Expr) -> Option<KeyType> {
        let name = match arg {
            Expr::Path(_) => match Self::pair(arg) {
                Some((ty, name)) if ty == "Value" => name,
                _ => return None,
            },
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

    /// `T` and `name` of the path `T::name`.
    fn pair(expr: &Expr) -> Option<(String, String)> {
        let Expr::Path(path) = expr else { return None };
        let segments = &path.path.segments;
        (segments.len() == 2)
            .then(|| (segments[0].ident.to_string(), segments[1].ident.to_string()))
    }

    /// The shape of what a function gives, when `expr` names or writes the function.
    fn result(&self, function: &Expr, given: Option<Shape>) -> Option<Shape> {
        if let Expr::Closure(closure) = function {
            let mut inside = self.clone();
            for pat in &closure.inputs {
                inside.bind(pat, given.clone());
            }
            return inside.shape(&closure.body);
        }
        let (ty, name) = Self::pair(function)?;
        match (ty.as_str(), name.as_str()) {
            ("String", "from" | "new" | "with_capacity")
            | ("ToString" | "str" | "String", "to_string")
            | ("str", "to_owned" | "to_lowercase" | "to_uppercase" | "trim") => Some(Shape::Text),
            ("f64", "from" | "max" | "min") => Some(Shape::Number),
            _ => None,
        }
    }

    /// The shape of the value of a block: its last expression.
    fn block(&self, block: &Block) -> Option<Shape> {
        let mut inside = self.clone();
        let (last, before) = block.stmts.split_last()?;
        for stmt in before {
            if let Stmt::Local(local) = stmt {
                inside.bind_local(local);
            }
        }
        match last {
            Stmt::Expr(expr, None) => inside.shape(expr),
            Stmt::Expr(expr, Some(_)) => inside.shape(expr).filter(|shape| *shape == Shape::Never),
            Stmt::Macro(mac) => Self::of_macro(&mac.mac)
                .filter(|shape| mac.semi_token.is_none() || *shape == Shape::Never),
            _ => None,
        }
    }

    fn of_macro(mac: &syn::Macro) -> Option<Shape> {
        match mac.path.get_ident()?.to_string().as_str() {
            "format" => Some(Shape::Text),
            "matches" => Some(Shape::Bool),
            "panic" | "unreachable" | "todo" | "unimplemented" => Some(Shape::Never),
            _ => None,
        }
    }

    pub fn shape(&self, expr: &Expr) -> Option<Shape> {
        match expr {
            Expr::Lit(lit) => match &lit.lit {
                Lit::Float(_) => Some(Shape::Number),
                Lit::Int(int) => match int.suffix() {
                    "" => Some(Shape::Integer),
                    "f64" | "f32" | "i32" | "u32" | "i16" | "u16" | "i8" | "u8" => {
                        Some(Shape::Number)
                    }
                    _ => None,
                },
                Lit::Bool(_) => Some(Shape::Bool),
                Lit::Str(_) => Some(Shape::Text),
                _ => None,
            },
            Expr::Paren(paren) => self.shape(&paren.expr),
            Expr::Group(group) => self.shape(&group.expr),
            Expr::Reference(reference) => self.shape(&reference.expr),
            Expr::Unary(unary) => match unary.op {
                UnOp::Neg(_) => self.shape(&unary.expr).filter(Shape::is_number),
                UnOp::Not(_) => self
                    .shape(&unary.expr)
                    .filter(|shape| *shape == Shape::Bool),
                _ => self.shape(&unary.expr),
            },
            Expr::Path(path) => {
                let name = path.path.get_ident()?;
                let (_, shape) = self.names.iter().rev().find(|(known, _)| name == known)?;
                shape.clone()
            }
            // A setting is its literal.
            Expr::Field(field) => {
                let (Expr::Path(base), Member::Named(name)) = (&*field.base, &field.member) else {
                    return None;
                };
                let known = self.settings.iter().find(|(setting, _)| name == setting);
                let (_, value) = known.filter(|_| base.path.is_ident("self"))?;
                self.shape(value)
            }
            Expr::Cast(cast) => Self::declared(&cast.ty),
            Expr::Binary(binary) => self.binary(binary),
            Expr::Macro(mac) => Self::of_macro(&mac.mac),
            Expr::Call(call) => self.call(call),
            Expr::MethodCall(call) => self.method(call),
            Expr::Try(tried) => self.shape(&tried.expr)?.inner(),
            Expr::Block(block) => self.block(&block.block),
            Expr::If(branch) => {
                let mut inside = self.clone();
                inside.bind_condition(&branch.cond);
                let then = inside.block(&branch.then_branch)?;
                let (_, other) = branch.else_branch.as_ref()?;
                then.join(self.shape(other)?)
            }
            Expr::Match(matched) => {
                let given = self.shape(&matched.expr);
                let mut all = Shape::Never;
                for arm in &matched.arms {
                    let mut inside = self.clone();
                    inside.bind(&arm.pat, given.clone());
                    all = all.join(inside.shape(&arm.body)?)?;
                }
                Some(all)
            }
            Expr::Return(_) | Expr::Break(_) | Expr::Continue(_) => Some(Shape::Never),
            _ => None,
        }
    }

    fn binary(&self, binary: &syn::ExprBinary) -> Option<Shape> {
        match binary.op {
            BinOp::Eq(_)
            | BinOp::Ne(_)
            | BinOp::Lt(_)
            | BinOp::Le(_)
            | BinOp::Gt(_)
            | BinOp::Ge(_)
            | BinOp::And(_)
            | BinOp::Or(_) => Some(Shape::Bool),
            BinOp::Add(_) if self.shape(&binary.left) == Some(Shape::Text) => Some(Shape::Text),
            BinOp::Add(_) | BinOp::Sub(_) | BinOp::Mul(_) | BinOp::Div(_) | BinOp::Rem(_) => {
                let left = self.shape(&binary.left).filter(Shape::is_number)?;
                let right = self.shape(&binary.right).filter(Shape::is_number)?;
                left.join(right)
            }
            _ => None,
        }
    }

    fn call(&self, call: &syn::ExprCall) -> Option<Shape> {
        if let Expr::Path(path) = &*call.func {
            if (path.path.is_ident("Some") || path.path.is_ident("Ok")) && call.args.len() == 1 {
                return self.shape(&call.args[0]).map(Shape::maybe);
            }
        }
        if let Some(read) = Self::read_type(&call.func) {
            return Shape::of_key(read).map(Shape::maybe);
        }
        self.result(&call.func, None)
    }

    /// The shape of what a method of the standard library or of `Value` gives.
    fn method(&self, call: &syn::ExprMethodCall) -> Option<Shape> {
        let name = call.method.to_string();
        let receiver = || self.shape(&call.receiver);
        let argument = |at: usize| call.args.iter().nth(at);
        match name.as_str() {
            "to_string" | "to_lowercase" | "to_uppercase" | "trim" | "trim_start" | "trim_end" => {
                Some(Shape::Text)
            }
            "as_str" | "replace" | "to_ascii_lowercase" | "to_ascii_uppercase" => {
                receiver().filter(|shape| *shape == Shape::Text)
            }
            "has" | "contains" | "contains_key" | "starts_with" | "ends_with" | "is_empty"
            | "is_some" | "is_none" | "is_ok" | "is_err" | "is_nan" | "is_some_and" => {
                Some(Shape::Bool)
            }
            "as_f64" => Some(Shape::Number.maybe()),
            "as_bool" => Some(Shape::Bool.maybe()),
            "round" | "floor" | "ceil" | "trunc" | "fract" | "abs" | "signum" | "sqrt" | "cbrt"
            | "powi" | "powf" | "exp" | "ln" | "log10" | "log2" | "rem_euclid" | "mul_add" => {
                receiver().filter(|shape| *shape == Shape::Number)
            }
            "clone" | "cloned" | "copied" | "to_owned" | "as_ref" | "as_deref" | "max" | "min"
            | "clamp" | "filter" | "or" | "or_else" | "ok" | "ok_or" | "ok_or_else" | "map_err" => {
                receiver()
            }
            "unwrap" | "expect" | "unwrap_or" | "unwrap_or_else" | "unwrap_or_default" => {
                receiver()?.inner()
            }
            "and_then" => match Self::read_type(argument(0)?) {
                Some(read) => Shape::of_key(read).map(Shape::maybe),
                None => self.result(argument(0)?, receiver().and_then(Shape::inner)),
            },
            "map" => self
                .result(argument(0)?, receiver().and_then(Shape::inner))
                .map(Shape::maybe),
            "map_or" => {
                let default = self.shape(argument(0)?)?;
                let given = receiver().and_then(Shape::inner);
                default.join(self.result(argument(1)?, given)?)
            }
            _ => None,
        }
    }
}
