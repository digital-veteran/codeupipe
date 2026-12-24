// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::{Filter, StepError};
use syn::spanned::Spanned;
use syn::{Expr, Fields, ImplItem, Item, ItemImpl, Lit, Member, Stmt, Type, UnOp};

use crate::compile_run::CompileRun;
use crate::contract::Contract;
use crate::place::Place;
use crate::read_contract::{key_test, plain_value, read_contract};
use crate::refusal::Refusal;
use crate::source::Source;
use crate::step::{Role, Step, StepPlan};

/// Finds `impl NamedPipeline for <pipeline>`, and reads its `add_steps`: each
/// step, its role, and each setting with the literal that the pipeline
/// gives it (from a struct literal or a constructor such as `new`).
pub struct ResolvePipelineFilter;

impl ResolvePipelineFilter {
    /// The last name of a type: `Filter` for `codeupipe::Filter<Payload>`.
    fn last_name(path: &syn::Path) -> String {
        path.segments
            .last()
            .map(|segment| segment.ident.to_string())
            .unwrap_or_default()
    }

    fn type_name(ty: &Type) -> String {
        match ty {
            Type::Path(path) => Self::last_name(&path.path),
            _ => String::new(),
        }
    }

    /// A literal setting: text, a number (also negative), or true or false.
    fn is_literal(expr: &Expr) -> bool {
        match expr {
            Expr::Lit(_) => true,
            Expr::Unary(unary) => {
                matches!(unary.op, UnOp::Neg(_))
                    && matches!(&*unary.expr, Expr::Lit(lit) if matches!(lit.lit, Lit::Int(_) | Lit::Float(_)))
            }
            Expr::Paren(paren) => Self::is_literal(&paren.expr),
            _ => false,
        }
    }

    fn has_type(sources: &[Source], name: &str) -> bool {
        sources.iter().any(|source| {
            source.tree.items.iter().any(|item| match item {
                Item::Struct(item) => item.ident == name,
                Item::Enum(item) => item.ident == name,
                _ => false,
            })
        })
    }

    /// The fields of `struct name`, with their types, and the file.
    fn fields(sources: &[Source], name: &str) -> Vec<(String, Type)> {
        for source in sources {
            for item in &source.tree.items {
                if let Item::Struct(item) = item {
                    if item.ident == name {
                        if let Fields::Named(named) = &item.fields {
                            return named
                                .named
                                .iter()
                                .filter_map(|field| {
                                    Some((field.ident.as_ref()?.to_string(), field.ty.clone()))
                                })
                                .collect();
                        }
                    }
                }
            }
        }
        Vec::new()
    }

    /// The setting as the step keeps it: a `String` field gets `String::from(literal)`.
    fn kept(literal: Expr, ty: Option<&Type>) -> Expr {
        match ty {
            Some(ty) if Self::type_name(ty) == "String" => {
                syn::parse_quote!(String::from(#literal))
            }
            _ => literal,
        }
    }

    /// The Predicate of a Valve or of a step contract. `settings` are those of
    /// the step that has the contract.
    fn predicate(
        sources: &[Source],
        path: &str,
        expr: &Expr,
        settings: &[(String, Expr)],
    ) -> Result<Step, Refusal> {
        if !Self::has_type(sources, "KeyPredicate") {
            if let Some(test) = key_test(path, expr, settings) {
                return Ok(test?.step(Place::of(path, expr.span())));
            }
        }
        Self::step(sources, path, expr, Role::Predicate, settings)
    }

    /// The name of the trait of a step: `Filter`, `AsyncFilter`, `Tap`, or `AsyncTap`.
    fn trait_of(role: Role, asynchronous: bool) -> String {
        let plain = format!("{role:?}");
        if asynchronous {
            format!("Async{plain}")
        } else {
            plain
        }
    }

    /// True when `impl AsyncFilter for name` or `impl AsyncTap for name` is in the paths.
    fn is_async(sources: &[Source], name: &str, role: Role) -> bool {
        if role == Role::Predicate {
            return false;
        }
        Self::step_impl(sources, name, &Self::trait_of(role, true)).is_some()
    }

    /// `impl Filter for name`, `impl AsyncTap for name` and so on, and its file.
    fn step_impl<'a>(
        sources: &'a [Source],
        name: &str,
        trait_name: &str,
    ) -> Option<(&'a Source, &'a ItemImpl)> {
        sources.iter().find_map(|source| {
            source.tree.items.iter().find_map(|item| match item {
                Item::Impl(imp)
                    if Self::type_name(&imp.self_ty) == name
                        && imp
                            .trait_
                            .as_ref()
                            .is_some_and(|(_, path, _)| Self::last_name(path) == trait_name) =>
                {
                    Some((source, imp))
                }
                _ => None,
            })
        })
    }

    /// What the step requires and ensures. A Predicate has no step contract.
    fn contract(
        sources: &[Source],
        name: &str,
        role: Role,
        asynchronous: bool,
        settings: &[(String, Expr)],
    ) -> Result<Contract, Refusal> {
        if role == Role::Predicate {
            return Ok(Contract::default());
        }
        let Some((source, imp)) =
            Self::step_impl(sources, name, &Self::trait_of(role, asynchronous))
        else {
            return Ok(Contract::default()); // LowerStepsFilter refuses the step
        };
        read_contract(&source.path, imp, &|condition| {
            Self::predicate(sources, &source.path, condition, settings)
        })
    }

    /// `T`, `T { field: literal }`, or `T::new(literal, ...)` to a step. In a
    /// step contract an argument can also be a setting: `given` has them.
    fn step(
        sources: &[Source],
        path: &str,
        expr: &Expr,
        role: Role,
        given: &[(String, Expr)],
    ) -> Result<Step, Refusal> {
        let place = Place::of(path, expr.span());
        let fix = "Make the step as T, as T { field: literal }, or as T::new(literal, ...)";
        let (type_name, settings) = match expr {
            Expr::Path(p) if p.path.segments.len() == 1 => (Self::last_name(&p.path), Vec::new()),
            Expr::Struct(literal) => {
                let name = Self::last_name(&literal.path);
                let types = Self::fields(sources, &name);
                let mut settings = Vec::new();
                for field in &literal.fields {
                    let value = plain_value(&field.expr, given);
                    if !Self::is_literal(&value) {
                        return Err(Refusal::new(
                            Place::of(path, field.expr.span()),
                            "A setting that is not a literal",
                            "Give each setting as text, a number, or true or false",
                        ));
                    }
                    let Member::Named(ident) = &field.member else {
                        return Err(Refusal::new(place, "A step of a tuple struct", fix));
                    };
                    let ty = types
                        .iter()
                        .find(|(name, _)| ident == name)
                        .map(|(_, ty)| ty);
                    settings.push((ident.to_string(), Self::kept(value, ty)));
                }
                (name, settings)
            }
            Expr::Call(call) => {
                let Expr::Path(func) = &*call.func else {
                    return Err(Refusal::new(
                        place,
                        "A step that is made in another way",
                        fix,
                    ));
                };
                if func.path.segments.len() != 2 {
                    return Err(Refusal::new(
                        place,
                        "A step that is made in another way",
                        fix,
                    ));
                }
                let name = func.path.segments[0].ident.to_string();
                let constructor = func.path.segments[1].ident.to_string();
                let args: Vec<Expr> = call.args.iter().map(|a| plain_value(a, given)).collect();
                for (arg, value) in call.args.iter().zip(&args) {
                    if !Self::is_literal(value) {
                        return Err(Refusal::new(
                            Place::of(path, arg.span()),
                            "A setting that is not a literal",
                            "Give each setting as text, a number, or true or false",
                        ));
                    }
                }
                (
                    name.clone(),
                    Self::constructor(sources, &name, &constructor, &args, &place)?,
                )
            }
            _ => {
                return Err(Refusal::new(
                    place,
                    "A step that is made in another way",
                    fix,
                ))
            }
        };
        if !Self::has_type(sources, &type_name) {
            return Err(Refusal::new(
                place,
                format!("There is no source for `{type_name}` in the paths"),
                "Give the file of each step",
            ));
        }
        let asynchronous = Self::is_async(sources, &type_name, role);
        let contract = Self::contract(sources, &type_name, role, asynchronous, &settings)?;
        Ok(Step {
            role,
            type_name,
            settings,
            contract,
            key_test: None,
            asynchronous,
            place,
        })
    }

    /// The settings that `T::constructor(args)` gives: each field must be a parameter (perhaps made into a
    /// `String`) or a literal.
    fn constructor(
        sources: &[Source],
        name: &str,
        constructor: &str,
        args: &[Expr],
        place: &Place,
    ) -> Result<Vec<(String, Expr)>, Refusal> {
        for source in sources {
            for item in &source.tree.items {
                let Item::Impl(imp) = item else { continue };
                if imp.trait_.is_some() || Self::type_name(&imp.self_ty) != name {
                    continue;
                }
                for impl_item in &imp.items {
                    let ImplItem::Fn(func) = impl_item else {
                        continue;
                    };
                    if func.sig.ident != constructor {
                        continue;
                    }
                    let params: Vec<String> = func
                        .sig
                        .inputs
                        .iter()
                        .filter_map(|input| match input {
                            syn::FnArg::Typed(typed) => match &*typed.pat {
                                syn::Pat::Ident(ident) => Some(ident.ident.to_string()),
                                _ => None,
                            },
                            _ => None,
                        })
                        .collect();
                    let computes = |span| {
                        Refusal::new(
                            Place::of(&source.path, span),
                            format!("`{name}::{constructor}` computes its settings"),
                            "Keep each parameter as it is, and compute in the method of the step",
                        )
                    };
                    let Some(Stmt::Expr(Expr::Struct(made), None)) = func.block.stmts.last() else {
                        return Err(computes(func.block.span()));
                    };
                    if func.block.stmts.len() != 1 {
                        return Err(computes(func.block.span()));
                    }
                    let types = Self::fields(sources, name);
                    let mut settings = Vec::new();
                    for field in &made.fields {
                        let Member::Named(ident) = &field.member else {
                            return Err(computes(field.span()));
                        };
                        let value = Self::parameter(&field.expr)
                            .and_then(|param| params.iter().position(|p| *p == param))
                            .map(|at| args[at].clone());
                        let value = match value {
                            Some(value) => value,
                            None if Self::is_literal(&field.expr) => field.expr.clone(),
                            None => return Err(computes(field.expr.span())),
                        };
                        let ty = types
                            .iter()
                            .find(|(field_name, _)| ident == field_name)
                            .map(|(_, ty)| ty);
                        settings.push((ident.to_string(), Self::kept(value, ty)));
                    }
                    return Ok(settings);
                }
            }
        }
        Err(Refusal::new(
            place.clone(),
            format!("There is no `{name}::{constructor}` in the paths"),
            "Give the file of each step",
        ))
    }

    /// The parameter that a field keeps: `rate`, `key.to_string()`, `key.into()`, `String::from(key)`.
    fn parameter(expr: &Expr) -> Option<String> {
        match expr {
            Expr::Path(path) if path.path.segments.len() == 1 => Some(Self::last_name(&path.path)),
            Expr::MethodCall(call)
                if call.args.is_empty()
                    && ["to_string", "into", "to_owned"]
                        .contains(&call.method.to_string().as_str()) =>
            {
                Self::parameter(&call.receiver)
            }
            Expr::Call(call)
                if call.args.len() == 1
                    && matches!(&*call.func, Expr::Path(p) if p.path.segments.len() == 2 && p.path.segments[0].ident == "String" && p.path.segments[1].ident == "from") =>
            {
                Self::parameter(&call.args[0])
            }
            _ => None,
        }
    }
}

impl ResolvePipelineFilter {
    /// `impl NamedPipeline for name`, and its file.
    fn pipeline_impl<'a>(sources: &'a [Source], name: &str) -> Option<(&'a Source, &'a ItemImpl)> {
        sources.iter().find_map(|source| {
            source.tree.items.iter().find_map(|item| match item {
                Item::Impl(imp)
                    if Self::type_name(&imp.self_ty) == name
                        && imp.trait_.as_ref().is_some_and(|(_, path, _)| {
                            Self::last_name(path) == "NamedPipeline"
                        }) =>
                {
                    Some((source, imp))
                }
                _ => None,
            })
        })
    }

    /// The name in `Pipeline::named(Name)`.
    fn nested_name(expr: &Expr) -> Option<String> {
        let Expr::Call(call) = expr else { return None };
        let Expr::Path(func) = &*call.func else {
            return None;
        };
        let segments: Vec<String> = func
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        if !segments.ends_with(&["Pipeline".to_string(), "named".to_string()]) {
            return None;
        }
        match call.args.first() {
            Some(Expr::Path(p)) if call.args.len() == 1 && p.path.segments.len() == 1 => {
                Some(Self::last_name(&p.path))
            }
            _ => None,
        }
    }

    /// The type of the Hook in `use_hook(Name)`, `use_hook(Name::new(..))` or
    /// `use_hook(Name { .. })`.
    fn hook_name(expr: &Expr) -> Option<String> {
        match expr {
            Expr::Path(path) => Some(Self::last_name(&path.path)),
            Expr::Struct(made) => Some(Self::last_name(&made.path)),
            Expr::Call(call) => match &*call.func {
                Expr::Path(func) => {
                    let segments = &func.path.segments;
                    let at = segments.len().saturating_sub(2);
                    Some(segments[at].ident.to_string())
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// What the pipeline itself requires and ensures.
    fn own_contract(
        sources: &[Source],
        source: &Source,
        imp: &ItemImpl,
    ) -> Result<Contract, Refusal> {
        read_contract(&source.path, imp, &|condition| {
            Self::predicate(sources, &source.path, condition, &[])
        })
    }

    /// True when a step of the plans, or of a nested pipeline, is async.
    pub(crate) fn waits(plans: &[StepPlan]) -> bool {
        plans.iter().any(|plan| match plan {
            StepPlan::Filter(step) | StepPlan::Tap(step) | StepPlan::Valve(_, step) => {
                step.asynchronous
            }
            StepPlan::Nested(_, _, inner) => Self::waits(inner),
        })
    }

    fn is_false(expr: &Expr) -> bool {
        matches!(expr, Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(flag), .. }) if !flag.value)
    }

    /// The steps of `add_steps`, with the steps of each nested pipeline in
    /// place. `within` holds the pipelines that are being read, so that a
    /// pipeline nested in itself is refused.
    fn steps(
        sources: &[Source],
        source: &Source,
        imp: &ItemImpl,
        within: &mut Vec<String>,
        hooks: &mut Vec<String>,
    ) -> Result<Vec<StepPlan>, Refusal> {
        if let Some((_, path, _)) = &imp.trait_ {
            if let syn::PathArguments::AngleBracketed(args) =
                &path.segments.last().expect("a trait has a name").arguments
            {
                let payload = args.args.iter().all(|arg| matches!(arg, syn::GenericArgument::Type(ty) if Self::type_name(ty) == "Payload"));
                if !payload {
                    return Err(Refusal::new(
                        Place::of(&source.path, path.span()),
                        "A pipeline of a type of your own",
                        "It is plain data already: compile a pipeline of Payload",
                    ));
                }
            }
        }
        let add_steps = imp.items.iter().find_map(|item| match item {
            ImplItem::Fn(func) if func.sig.ident == "add_steps" => Some(func),
            _ => None,
        });
        let Some(add_steps) = add_steps else {
            return Err(Refusal::new(
                Place::of(&source.path, imp.span()),
                "The pipeline has no add_steps",
                "Add its steps in add_steps",
            ));
        };
        let mut steps = Vec::new();
        for stmt in &add_steps.block.stmts {
            let Stmt::Expr(Expr::MethodCall(call), Some(_)) = stmt else {
                if matches!(stmt, Stmt::Local(_)) {
                    continue; // a name for a setting: the step that uses it is refused, since a setting is a literal
                }
                return Err(Refusal::new(
                    Place::of(&source.path, stmt.span()),
                    "add_steps does more than add steps",
                    "Keep only the add_... calls",
                ));
            };
            let place = Place::of(&source.path, call.span());
            let args: Vec<&Expr> = call.args.iter().collect();
            let plan = match (call.method.to_string().as_str(), args.as_slice()) {
                ("add_filter", [step]) => {
                    StepPlan::Filter(Self::step(sources, &source.path, step, Role::Filter, &[])?)
                }
                ("add_tap", [step]) => {
                    StepPlan::Tap(Self::step(sources, &source.path, step, Role::Tap, &[])?)
                }
                ("add_valve", [predicate, filter]) => StepPlan::Valve(
                    Self::predicate(sources, &source.path, predicate, &[])?,
                    Self::step(sources, &source.path, filter, Role::Filter, &[])?,
                ),
                ("use_hook", [hook]) => {
                    if within.len() > 1 {
                        return Err(Refusal::new(
                            place,
                            "A Hook on a nested pipeline: its steps are compiled in place",
                            "Add the Hook to the outer pipeline",
                        ));
                    }
                    let Some(name) = Self::hook_name(hook) else {
                        return Err(Refusal::new(
                            place,
                            "A Hook that is made in another way",
                            "Make it as use_hook(T), T::new(..) or T { .. }",
                        ));
                    };
                    hooks.push(name);
                    continue;
                }
                // Timing is the choice of the caller of a compiled run.
                ("observe", [_, lineage]) if Self::is_false(lineage) => continue,
                ("observe", _) => {
                    return Err(Refusal::new(
                        place,
                        "observe() with lineage: the compiled code has no Payload to label",
                        "Turn lineage off, or run the pipeline itself",
                    ))
                }
                ("add_pipeline", [nested]) => {
                    let Some(name) = Self::nested_name(nested) else {
                        return Err(Refusal::new(
                            place,
                            "A nested pipeline that is made in another way",
                            "Make it as Pipeline::named(T)",
                        ));
                    };
                    if within.contains(&name) {
                        return Err(Refusal::new(
                            place,
                            format!("`{name}` is nested in itself"),
                            "Take the inner add_pipeline out",
                        ));
                    }
                    let Some((inner_source, inner)) = Self::pipeline_impl(sources, &name) else {
                        return Err(Refusal::new(
                            place,
                            format!("There is no `impl NamedPipeline for {name}` in the paths"),
                            "Give the file of each pipeline",
                        ));
                    };
                    within.push(name.clone());
                    let inner_steps = Self::steps(sources, inner_source, inner, within, hooks)?;
                    within.pop();
                    StepPlan::Nested(
                        name,
                        Self::own_contract(sources, inner_source, inner)?,
                        inner_steps,
                    )
                }
                (method, _) => {
                    return Err(Refusal::new(
                        place,
                        format!("`{method}` is not a call that adds a step"),
                        "Keep only the add_... calls",
                    ))
                }
            };
            steps.push(plan);
        }
        Ok(steps)
    }
}

impl Filter<CompileRun> for ResolvePipelineFilter {
    fn call(&self, run: &mut CompileRun) -> Result<(), StepError> {
        let Some((source, imp)) = Self::pipeline_impl(&run.sources, &run.pipeline) else {
            let path = run.paths.first().cloned().unwrap_or_default();
            return Err(Refusal::new(
                Place {
                    path,
                    line: 0,
                    col: 0,
                },
                format!(
                    "There is no `impl NamedPipeline for {}` in the paths",
                    run.pipeline
                ),
                "Give the file of the pipeline, and its name",
            )
            .into());
        };
        let name = run
            .pipeline
            .strip_suffix("Pipeline")
            .unwrap_or(&run.pipeline);
        run.data = format!("{}Data", if name.is_empty() { &run.pipeline } else { name });
        let mut within = vec![run.pipeline.clone()];
        let mut hooks = Vec::new();
        run.steps = Self::steps(&run.sources, source, imp, &mut within, &mut hooks)?;
        run.contract = Self::own_contract(&run.sources, source, imp)?;
        // An async Hook makes the run async too: `run` refuses it, as Pipeline::run does.
        let async_hook = hooks
            .iter()
            .any(|hook| Self::step_impl(&run.sources, hook, "AsyncHook").is_some());
        run.asynchronous = async_hook || Self::waits(&run.steps);
        run.hooks = hooks;
        Ok(())
    }
}
