// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::{Filter, StepError};
use quote::{format_ident, quote, ToTokens};
use syn::spanned::Spanned;
use syn::visit_mut::VisitMut;
use syn::{Expr, FnArg, ImplItem, ImplItemFn, Item, Pat, Stmt, Type, UseTree};

use crate::compile_run::CompileRun;
use crate::contract::{Contract, KeyTest};
use crate::key_type::KeyType;
use crate::key_use::KeyUse;
use crate::lowered_step::LoweredStep;
use crate::payload_rewriter::PayloadRewriter;
use crate::refusal::Refusal;
use crate::shape_scope::ShapeScope;
use crate::source::Source;
use crate::step::{Role, Step, StepPlan};

/// Each step to a plain function on the compiled struct: the body of its
/// `call` (a Filter), `test` (a Predicate) or `observe` (a Tap), rewritten by
/// PayloadRewriter. The `use` items of the step file come with it. Each
/// condition of a step contract is a Predicate, after its step.
pub struct LowerStepsFilter;

impl LowerStepsFilter {
    fn snake(name: &str) -> String {
        let mut out = String::new();
        for (at, c) in name.chars().enumerate() {
            if c.is_uppercase() && at > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        }
        out
    }

    fn type_name(ty: &Type) -> String {
        match ty {
            Type::Path(path) => path
                .path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default(),
            _ => String::new(),
        }
    }

    /// A `use` that the compiled module keeps: not of codeupipe, and not of the project (`super`, `crate`, `self`).
    fn kept_use(tree: &UseTree) -> bool {
        match tree {
            UseTree::Path(path) => {
                !["codeupipe", "super", "crate", "self"].contains(&path.ident.to_string().as_str())
            }
            UseTree::Name(name) => name.ident != "codeupipe",
            _ => true,
        }
    }

    /// The method of the role in `impl <Trait> for <step>`, with its file. An
    /// async step is in `AsyncFilter` or `AsyncTap`.
    fn method<'a>(sources: &'a [Source], step: &Step) -> Option<(&'a Source, &'a ImplItemFn)> {
        let (trait_name, method) = match (step.role, step.asynchronous) {
            (Role::Filter, false) => ("Filter", "call"),
            (Role::Filter, true) => ("AsyncFilter", "call"),
            (Role::Predicate, _) => ("Predicate", "test"),
            (Role::Tap, false) => ("Tap", "observe"),
            (Role::Tap, true) => ("AsyncTap", "observe"),
        };
        sources.iter().find_map(|source| {
            source.tree.items.iter().find_map(|item| match item {
                Item::Impl(imp)
                    if Self::type_name(&imp.self_ty) == step.type_name
                        && imp.trait_.as_ref().is_some_and(|(_, path, _)| {
                            path.segments.last().is_some_and(|s| s.ident == trait_name)
                        }) =>
                {
                    imp.items.iter().find_map(|item| match item {
                        ImplItem::Fn(func) if func.sig.ident == method => Some((source, func)),
                        _ => None,
                    })
                }
                _ => None,
            })
        })
    }

    /// A `KeyPredicate` as a function: is the field there, and does it have the
    /// type? A field of a plain type has that type when it is there.
    fn lower_key_test(run: &mut CompileRun, step: &Step, test: &KeyTest, name: String) {
        run.uses.push(KeyUse {
            key: test.key.clone(),
            key_type: test.key_type.as_deref().map(|key_type| match key_type {
                "Number" => KeyType::Number,
                "Bool" => KeyType::Bool,
                "String" => KeyType::Text,
                _ => KeyType::Any,
            }),
            asks: true,
            step: step.type_name.clone(),
            place: step.place.clone(),
        });
        let known = run.keys.iter().find(|(key, ..)| *key == test.key);
        let any = known.map_or(true, |(_, _, key_type)| *key_type == KeyType::Any);
        let field = format_ident!("{}", PayloadRewriter::field_of(&test.key));
        let answer: syn::Expr = match &test.key_type {
            Some(key_type) if any => {
                let variant = format_ident!("{}", key_type);
                let shape: syn::Pat = match key_type.as_str() {
                    "Null" => syn::parse_quote!(Value::Null),
                    _ => syn::parse_quote!(Value::#variant(_)),
                };
                syn::parse_quote! {
                    payload.#field.as_ref().is_some_and(|value| matches!(value, #shape))
                }
            }
            _ => syn::parse_quote!(payload.#field.is_some()),
        };
        let data = format_ident!("{}", run.data);
        let function = format_ident!("{}", name);
        let doc = format!(" {}", test.name());
        run.functions.push(LoweredStep {
            role: step.role,
            name,
            type_name: step.type_name.clone(),
            item: syn::parse_quote!(#[doc = #doc] fn #function(payload: &#data) -> bool { #answer }),
            copies: Vec::new(),
        });
    }

    /// The block of the future that an async method returns: its body is `Box::pin(async { ... })`, and
    /// nothing else. The future is not made: its body becomes the body of an `async fn`.
    fn future_body(path: &str, method: &ImplItemFn) -> Result<syn::Block, Refusal> {
        let refused = || {
            Refusal::new(
                crate::place::Place::of(path, method.sig.span()),
                "An async step that is not written as Box::pin(async { ... })",
                "Give the method a body of Box::pin(async move { ... }), and nothing else",
            )
        };
        let [Stmt::Expr(Expr::Call(made), None)] = method.block.stmts.as_slice() else {
            return Err(refused());
        };
        let Expr::Path(func) = &*made.func else {
            return Err(refused());
        };
        let names: Vec<String> = func
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        let future = match made.args.first() {
            Some(Expr::Async(future)) if made.args.len() == 1 => future,
            _ => return Err(refused()),
        };
        if names != ["Box", "pin"] {
            return Err(refused());
        }
        Ok(future.block.clone())
    }

    /// The conditions of a step contract, `requires` first.
    fn lower_contract(
        run: &mut CompileRun,
        contract: &Contract,
        number: &str,
    ) -> Result<(), Refusal> {
        let before = run.uses.len();
        for (side, conditions) in contract.sides() {
            for (at, condition) in conditions.iter().enumerate() {
                let step = &condition.predicate;
                let name = Self::snake(&step.type_name);
                Self::lower(run, step, format!("{number}_{side}_{}_{name}", at + 1))?;
            }
        }
        for key_use in &mut run.uses[before..] {
            key_use.asks = true;
        }
        Ok(())
    }

    fn lower(run: &mut CompileRun, step: &Step, name: String) -> Result<(), Refusal> {
        if let Some(test) = &step.key_test {
            Self::lower_key_test(run, step, test, name);
            return Ok(());
        }
        let sources = run.sources.clone();
        let Some((source, method)) = Self::method(&sources, step) else {
            let role = format!("{:?}", step.role);
            return Err(Refusal::new(
                step.place.clone(),
                format!(
                    "There is no `impl {role} for {}` in the paths",
                    step.type_name
                ),
                "Give the file of each step",
            ));
        };
        // An async step is written `Box::pin(async { ... })`: its body is the block of the future.
        let body = if step.asynchronous {
            Self::future_body(&source.path, method)?
        } else {
            method.block.clone()
        };
        let payload = method.sig.inputs.iter().find_map(|input| match input {
            FnArg::Typed(typed) => match &*typed.pat {
                Pat::Ident(ident) => Some(ident.ident.to_string()),
                _ => None,
            },
            FnArg::Receiver(_) => None,
        });
        let Some(payload) = payload else {
            return Err(Refusal::new(
                crate::place::Place::of(&source.path, method.sig.span()),
                "The Payload parameter has no name",
                "Give it a name",
            ));
        };
        let mut rewriter = PayloadRewriter {
            path: &source.path,
            step: &step.type_name,
            function: &name,
            payload: payload.clone(),
            copies: Vec::new(),
            copied: Vec::new(),
            snapshot: false,
            merges: false,
            settings: &step.settings,
            writes: step.role == Role::Filter,
            keys: &run.keys,
            uses: Vec::new(),
            constants: Vec::new(),
            in_key: false,
            shapes: ShapeScope::new(&step.settings),
            refusal: None,
        };
        let mut block = body;
        rewriter.visit_block_mut(&mut block);
        rewriter.check_left(block.to_token_stream());
        if let Some(refusal) = rewriter.refusal {
            return Err(refusal);
        }
        run.snapshot |= rewriter.snapshot;
        run.merges |= rewriter.merges;
        let copies = rewriter.copied;
        run.uses.extend(rewriter.uses);
        run.constants.extend(rewriter.constants);
        let data = format_ident!("{}", run.data);
        let payload = format_ident!("{}", payload);
        let function = format_ident!("{}", name);
        let doc = format!(" {}", step.type_name);
        let asynchronous = step.asynchronous.then(|| quote!(async));
        let item: syn::ItemFn = match step.role {
            Role::Filter => {
                syn::parse_quote!(#[doc = #doc] #asynchronous fn #function(#payload: &mut #data) -> Result<(), StepError> #block)
            }
            Role::Predicate => {
                syn::parse_quote!(#[doc = #doc] fn #function(#payload: &#data) -> bool #block)
            }
            Role::Tap => {
                syn::parse_quote!(#[doc = #doc] #asynchronous fn #function(#payload: &#data) -> Result<(), StepError> #block)
            }
        };
        for item in &source.tree.items {
            if let Item::Use(import) = item {
                if Self::kept_use(&import.tree)
                    && !run.imports.iter().any(|kept| {
                        kept.to_token_stream().to_string() == import.to_token_stream().to_string()
                    })
                {
                    run.imports.push(import.clone());
                }
            }
        }
        run.functions.push(LoweredStep {
            role: step.role,
            name,
            type_name: step.type_name.clone(),
            item,
            copies,
        });
        Ok(())
    }

    /// Each step in order, also the steps of a nested pipeline. `count` numbers
    /// them, and a nested pipeline that has a step contract.
    fn lower_all(
        run: &mut CompileRun,
        plans: &[StepPlan],
        count: &mut usize,
    ) -> Result<(), Refusal> {
        for plan in plans {
            if let StepPlan::Nested(_, contract, inner) = plan {
                if !contract.is_empty() {
                    *count += 1;
                    Self::lower_contract(run, contract, &format!("cup_{count:02}"))?;
                }
                Self::lower_all(run, inner, count)?;
                continue;
            }
            *count += 1;
            let number = format!("cup_{count:02}");
            match plan {
                StepPlan::Filter(step) | StepPlan::Tap(step) => {
                    Self::lower(
                        run,
                        step,
                        format!("{number}_{}", Self::snake(&step.type_name)),
                    )?;
                    Self::lower_contract(run, &step.contract, &number)?;
                }
                StepPlan::Valve(predicate, filter) => {
                    Self::lower(
                        run,
                        predicate,
                        format!("{number}_when_{}", Self::snake(&predicate.type_name)),
                    )?;
                    Self::lower(
                        run,
                        filter,
                        format!("{number}_{}", Self::snake(&filter.type_name)),
                    )?;
                    Self::lower_contract(run, &filter.contract, &number)?;
                }
                StepPlan::Nested(..) => unreachable!("handled above"),
            }
        }
        Ok(())
    }
}

impl Filter<CompileRun> for LowerStepsFilter {
    fn call(&self, run: &mut CompileRun) -> Result<(), StepError> {
        // This step runs twice: before the keys have types, and after, when a
        // read can be written for the type of its key.
        run.functions.clear();
        run.uses.clear();
        run.constants.clear();
        run.imports.clear();
        run.snapshot = false;
        run.merges = false;
        let plans = run.steps.clone();
        let contract = run.contract.clone();
        Self::lower_contract(run, &contract, "cup_00")?;
        Self::lower_all(run, &plans, &mut 0)?;
        Ok(())
    }
}
