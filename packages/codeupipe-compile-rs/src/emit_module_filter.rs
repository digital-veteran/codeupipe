// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::{Filter, StepError};
use quote::{format_ident, quote};

use crate::compile_run::CompileRun;
use proc_macro2::TokenStream;

use crate::emit_calls::{contract_support, support, Calls};
use crate::emit_value::value_support;
use crate::key_type::KeyType;

/// The compiled module: the struct of the keys, the struct that the steps
/// work on (when a key is text), the function of each text setting and of
/// each step, and `run`, formatted as Rust.
pub struct EmitModuleFilter;

impl EmitModuleFilter {
    /// `to_dict` and `merge` on the struct that the steps work on, when a
    /// step uses them.
    fn payload_methods(
        run: &CompileRun,
        target: proc_macro2::TokenStream,
    ) -> proc_macro2::TokenStream {
        let mut methods = Vec::new();
        if run.snapshot {
            let inserts = run.keys.iter().map(|(key, field, key_type)| {
                let field = format_ident!("{}", field);
                let value = match key_type {
                    KeyType::Number | KeyType::Bool => quote!(Value::from(*value)),
                    KeyType::Text => quote!(Value::from(&value[..])),
                    KeyType::Any => quote!(Value::clone(value)),
                };
                quote!(if let Some(value) = &self.#field { map.insert(#key, #value); })
            });
            let names = run.keys.iter().map(|(key, ..)| key);
            let others = if run.keys.is_empty() {
                quote!(for (key, value) in self.cup_other.iter() {
                    map.insert(key, value.clone());
                })
            } else {
                quote! {
                    for (key, value) in self.cup_other.iter() {
                        if !matches!(key, #(#names)|*) {
                            map.insert(key, value.clone());
                        }
                    }
                }
            };
            methods.push(quote! {
                #[doc = " The keys that are present, as a new map."]
                pub fn to_dict(&self) -> Map {
                    let mut map = Map::new();
                    #(#inserts)*
                    #others
                    map
                }
            });
        }
        if run.merges {
            let writes = run.keys.iter().map(|(_, field, _)| {
                let field = format_ident!("{}", field);
                quote!(if other.#field.is_some() { self.#field.clone_from(&other.#field); })
            });
            methods.push(quote! {
                #[doc = " Writes each key that `other` has."]
                fn merge(&mut self, other: &Self) {
                    #(#writes)*
                }
            });
        }
        if methods.is_empty() {
            return proc_macro2::TokenStream::new();
        }
        quote!(#target { #(#methods)* })
    }

    /// The names of the entry points, and what a run awaits. An async module
    /// has `run_async` and `run_observed_async`, and its Observer is an
    /// AsyncObserver, as `Pipeline::run_async` is.
    fn names(run: &CompileRun) -> Names {
        if run.asynchronous {
            Names {
                run: format_ident!("run_async"),
                observed: format_ident!("run_observed_async"),
                observer: format_ident!("AsyncObserver"),
                asyncness: Some(quote!(async)),
                wait: quote!(.await),
            }
        } else {
            Names {
                run: format_ident!("run"),
                observed: format_ident!("run_observed"),
                observer: format_ident!("Observer"),
                asyncness: None,
                wait: TokenStream::new(),
            }
        }
    }

    /// `run`, and the doc of `run_observed`. A pipeline with Hooks has no
    /// `run`: its caller gives an Observer, so the Hooks are not lost unseen.
    fn entry(run: &CompileRun, run_doc: &[String]) -> (TokenStream, String) {
        let names = Self::names(run);
        let (run_name, observed) = (&names.run, &names.observed);
        let (asyncness, wait) = (&names.asyncness, &names.wait);
        if run.hooks.is_empty() {
            let data = format_ident!("{}", run.data);
            let plain = quote! {
                #(#[doc = #run_doc])*
                pub #asyncness fn #run_name(input: &#data) -> Result<#data, StepError> {
                    #observed(input, &mut ())#wait
                }
            };
            return (
                plain,
                format!(" `{run_name}`, telling `observer` what happens."),
            );
        }
        let pipeline = &run.pipeline;
        let hooks = &run.hooks;
        let plain = quote! {
            #[doc = " The Hooks of the pipeline. Their code is not compiled: give"]
            #[doc = " `run_observed` an Observer that does their work."]
            pub const SOURCE_HOOKS: &[&str] = &[#(#hooks),*];
        };
        let doc = format!(
            " Runs the steps of {pipeline}, in order, telling `observer` what happens.\n {pipeline} has Hooks, so there is no `{run_name}`: give `&mut ()` to run with none."
        );
        (plain, doc)
    }

    /// The struct that borrows the caller's text and values, and `run` on it:
    /// what no step wrote is copied into the output at the end.
    fn work_and_run(run: &CompileRun, work: &str) -> proc_macro2::TokenStream {
        let data = format_ident!("{}", run.data);
        let work = format_ident!("{}", work);
        let pipeline = &run.pipeline;
        let work_doc = [
            format!(" The data while the steps of {pipeline} run. Text that no step has"),
            " written yet is the caller's, borrowed and not copied.".to_string(),
        ];
        let run_doc = [
            format!(" Runs the steps of {pipeline}, in order. The caller's text is read where"),
            " it is: only the text that no step wrote is copied into the output.".to_string(),
        ];
        let mut fields = Vec::new();
        let mut from_input = Vec::new();
        let mut to_output = Vec::new();
        for (_, field, key_type) in &run.keys {
            let field = format_ident!("{}", field);
            if let KeyType::Text | KeyType::Any = key_type {
                let borrowed = if *key_type == KeyType::Text {
                    quote!(str)
                } else {
                    quote!(Value)
                };
                let read = if *key_type == KeyType::Text {
                    quote!(as_deref())
                } else {
                    quote!(as_ref())
                };
                fields.push(quote!(pub #field: Option<::std::borrow::Cow<'a, #borrowed>>,));
                from_input
                    .push(quote!(#field: input.#field.#read.map(::std::borrow::Cow::Borrowed),));
                to_output.push(quote!(#field: payload.#field.map(::std::borrow::Cow::into_owned),));
            } else {
                let ty = key_type.rust();
                fields.push(quote!(pub #field: Option<#ty>,));
                from_input.push(quote!(#field: input.#field,));
                to_output.push(quote!(#field: payload.#field,));
            }
        }
        if run.snapshot {
            fields.push(quote!(#[doc = " The keys that no step names."] pub cup_other: &'a Map,));
            from_input.push(quote!(cup_other: &input.cup_other,));
            to_output.push(quote!(cup_other: payload.cup_other.clone(),));
        }
        let methods = Self::payload_methods(run, quote!(impl<'a> #work<'a>));
        let constants = &run.constants;
        let functions = run.functions.iter().map(|lowered| &lowered.item);
        let mut calls = Calls::new(&run.functions, quote!(#work<'_>), run.asynchronous);
        let (requires, ensures) = calls.own_checks(&run.pipeline, &run.contract);
        let observed = calls.observed(&run.steps);
        let (checked, nested) = (&calls.checked, &calls.nested);
        let (plain, observed_doc) = Self::entry(run, &run_doc);
        let names = Self::names(run);
        let (observed_name, observer, asyncness, wait) = (
            &names.observed,
            &names.observer,
            &names.asyncness,
            &names.wait,
        );
        quote! {
            #(#[doc = #work_doc])*
            #[derive(Clone)]
            pub struct #work<'a> {
                #(#fields)*
            }
            #methods
            #(#constants)*
            #(#functions)*
            #(#checked)*
            #(#nested)*
            #plain
            #[doc = #observed_doc]
            pub #asyncness fn #observed_name<O: for<'a> #observer<#work<'a>>>(
                input: &#data,
                observer: &mut O,
            ) -> Result<#data, StepError> {
                let mut payload = #work { #(#from_input)* };
                observer.before(None, &payload) #wait;
                #(#requires)*
                #(#observed)*
                #(#ensures)*
                observer.after(None, &payload) #wait;
                Ok(#data { #(#to_output)* })
            }
        }
    }
}

impl Filter<CompileRun> for EmitModuleFilter {
    fn call(&self, run: &mut CompileRun) -> Result<(), StepError> {
        let data = format_ident!("{}", run.data);
        let pipeline = &run.pipeline;
        let head = [
            format!(
                " Written by codeupipe-compile from {pipeline}. Do not edit it: compile again."
            ),
            String::new(),
            " Plain Rust, with no codeupipe: a struct with one field for each key that".to_string(),
            " the steps use, and one function for each step. An Observer can watch a".to_string(),
            " run. A Tap failure does not stop the run.".to_string(),
        ];
        let struct_doc =
            format!(" The data of {pipeline}: one field for each key that its steps use.");
        let run_doc = [format!(
            " Runs the steps of {pipeline}, in order, on a copy of `input`."
        )];
        let fields = run.keys.iter().map(|(key, field, key_type)| {
            let field = format_ident!("{}", field);
            let ty = key_type.rust();
            let doc = format!(" The key {key:?}.");
            quote!(#[doc = #doc] pub #field: Option<#ty>,)
        });
        let other = run.snapshot.then(|| {
            quote!(#[doc = " The keys that no step names: `to_dict` gives them too."] pub cup_other: Map,)
        });
        let methods = match run.work {
            Some(_) => proc_macro2::TokenStream::new(),
            None => Self::payload_methods(run, quote!(impl #data)),
        };
        let functions = run.functions.iter().map(|lowered| &lowered.item);
        let imports = &run.imports;
        let constants = &run.constants;
        let support = support(run.asynchronous);
        let contract_error = contract_support(&run.contract, &run.steps);
        let value = value_support(run);
        let rest = match &run.work {
            Some(work) => Self::work_and_run(run, work),
            None => {
                let mut calls = Calls::new(&run.functions, quote!(#data), run.asynchronous);
                let (requires, ensures) = calls.own_checks(&run.pipeline, &run.contract);
                let observed = calls.observed(&run.steps);
                let (checked, nested) = (&calls.checked, &calls.nested);
                let (plain, observed_doc) = Self::entry(run, &run_doc);
                let names = Self::names(run);
                let (observed_name, observer, asyncness, wait) = (
                    &names.observed,
                    &names.observer,
                    &names.asyncness,
                    &names.wait,
                );
                quote! {
                    #(#constants)*
                    #(#functions)*
                    #(#checked)*
                    #(#nested)*
                    #plain
                    #[doc = #observed_doc]
                    pub #asyncness fn #observed_name<O: #observer<#data>>(
                        input: &#data,
                        observer: &mut O,
                    ) -> Result<#data, StepError> {
                        let mut payload = input.clone();
                        observer.before(None, &payload) #wait;
                        #(#requires)*
                        #(#observed)*
                        #(#ensures)*
                        observer.after(None, &payload) #wait;
                        Ok(payload)
                    }
                }
            }
        };
        let file = quote! {
            #(#![doc = #head])*
            #(#imports)*
            #[doc = " The error of a step."]
            pub type StepError = Box<dyn std::error::Error + Send + Sync>;
            #[doc = #struct_doc]
            #[derive(Clone, Debug, Default, PartialEq)]
            pub struct #data {
                #(#fields)*
                #other
            }
            #methods
            #value
            #support
            #contract_error
            #rest
        };
        let tree: syn::File = syn::parse2(file)?;
        run.module = prettyplease::unparse(&tree);
        Ok(())
    }
}

/// The names of the entry points of a module, and what a run awaits.
struct Names {
    run: syn::Ident,
    observed: syn::Ident,
    observer: syn::Ident,
    asyncness: Option<TokenStream>,
    wait: TokenStream,
}
