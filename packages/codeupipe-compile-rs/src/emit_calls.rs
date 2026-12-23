// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use std::collections::HashMap;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::contract::{Condition, Contract};
use crate::lowered_step::LoweredStep;
use crate::step::{Role, Step, StepPlan};

/// The calls of `run_observed`, with what an Observer is told around each
/// one, in the order of the live pipeline.
pub(crate) struct Calls<'a> {
    lowered: std::slice::Iter<'a, LoweredStep>,
    /// One function for each nested pipeline, and the type of its parameter.
    pub(crate) nested: Vec<TokenStream>,
    /// One function for each step with a step contract: the step with its checks.
    pub(crate) checked: Vec<TokenStream>,
    payload_type: TokenStream,
}

// cup: allow-plain a part of the emit step: it writes the calls
impl<'a> Calls<'a> {
    pub(crate) fn new(functions: &'a [LoweredStep], payload_type: TokenStream) -> Self {
        Calls {
            lowered: functions.iter(),
            nested: Vec::new(),
            checked: Vec::new(),
            payload_type,
        }
    }

    fn next(&mut self) -> syn::Ident {
        let lowered = self.lowered.next().expect("a function for each step");
        format_ident!("{}", lowered.name)
    }

    /// One `if` for each condition: the first that is false gives the error.
    fn checks(
        &mut self,
        label: &str,
        side: &str,
        conditions: &[Condition],
        payload: &TokenStream,
        fail: impl Fn(TokenStream) -> TokenStream,
    ) -> Vec<TokenStream> {
        conditions
            .iter()
            .map(|condition| {
                let test = self.next();
                let name = &condition.name;
                let fail = fail(quote!(unmet(#label, #side, #name)));
                quote!(if !#test(#payload) { #fail })
            })
            .collect()
    }

    /// The function of a Filter or a Tap. With a step contract, it is one that
    /// makes the checks around the step.
    fn step(&mut self, label: &str, step: &Step) -> syn::Ident {
        let function = self.next();
        if step.contract.is_empty() {
            return function;
        }
        let payload = quote!(payload);
        let fail = |error| quote!(return Err(#error););
        let requires = self.checks(label, "requires", &step.contract.requires, &payload, fail);
        let ensures = self.checks(label, "ensures", &step.contract.ensures, &payload, fail);
        let name = format_ident!("{}_checked", function);
        let doc = format!(" {}, with its step contract", step.type_name);
        let payload_type = &self.payload_type;
        let payload_type = match step.role {
            Role::Filter => quote!(&mut #payload_type),
            Role::Predicate | Role::Tap => quote!(&#payload_type),
        };
        let call = if ensures.is_empty() {
            quote!(#function(payload))
        } else {
            quote!(#function(payload)?; #(#ensures)* Ok(()))
        };
        self.checked.push(quote! {
            #[doc = #doc]
            fn #name(payload: #payload_type) -> Result<(), StepError> {
                #(#requires)*
                #call
            }
        });
        name
    }

    /// The checks of the pipeline itself, before and after its steps. Only the
    /// run fails: there is no step to name.
    pub(crate) fn own_checks(
        &mut self,
        label: &str,
        contract: &Contract,
    ) -> (Vec<TokenStream>, Vec<TokenStream>) {
        let payload = quote!(&payload);
        let fail = |error| {
            quote! {
                let error = #error;
                observer.on_error(None, &error, &payload);
                return Err(error);
            }
        };
        let requires = self.checks(label, "requires", &contract.requires, &payload, fail);
        let ensures = self.checks(label, "ensures", &contract.ensures, &payload, fail);
        (requires, ensures)
    }

    /// The label of each step, as the live pipeline gives it: the type name,
    /// with a number from its second use in one pipeline.
    fn label(uses: &mut HashMap<String, usize>, base: &str) -> String {
        let count = uses.entry(base.to_string()).or_insert(0);
        *count += 1;
        match *count {
            1 => base.to_string(),
            n => format!("{base}#{n}"),
        }
    }

    /// A call that stops the run when it fails.
    fn gated(label: &str, call: TokenStream) -> TokenStream {
        quote! {
            match #call {
                Ok(()) => observer.executed(#label),
                Err(error) => {
                    took(observer, #label, started);
                    return Err(failed(observer, #label, error, &payload));
                }
            }
        }
    }

    /// A step that is told of and timed: the time starts before `before` and
    /// ends after `after`, as in the live pipeline. A Tap is not timed.
    fn watched(&self, label: &str, body: TokenStream) -> TokenStream {
        let payload_type = &self.payload_type;
        quote! {
            let started = start::<#payload_type, O>(observer);
            observer.before(Some(#label), &payload);
            #body
            observer.after(Some(#label), &payload);
            took(observer, #label, started);
        }
    }

    /// The observed steps of the pipeline.
    pub(crate) fn observed(&mut self, plans: &[StepPlan]) -> Vec<TokenStream> {
        let mut uses = HashMap::new();
        let mut calls = Vec::new();
        for plan in plans {
            calls.push(match plan {
                StepPlan::Tap(step) => {
                    let label = Self::label(&mut uses, &step.type_name);
                    let tap = self.step(&label, step);
                    quote! {
                        if let Err(error) = #tap(&payload) {
                            observer.tap_error(#label, error);
                        }
                        observer.executed(#label);
                    }
                }
                StepPlan::Filter(step) => {
                    let label = Self::label(&mut uses, &step.type_name);
                    let filter = self.step(&label, step);
                    let call = Self::gated(&label, quote!(#filter(&mut payload)));
                    self.watched(&label, call)
                }
                StepPlan::Valve(_, step) => {
                    let label = Self::label(&mut uses, &step.type_name);
                    let (predicate, filter) = (self.next(), self.step(&label, step));
                    let call = Self::gated(&label, quote!(#filter(&mut payload)));
                    let body = quote! {
                        if #predicate(&payload) {
                            #call
                        } else {
                            observer.skipped(#label);
                        }
                    };
                    self.watched(&label, body)
                }
                StepPlan::Nested(name, contract, inner) => {
                    let label = Self::label(&mut uses, name);
                    let function = self.nested_function(name, contract, inner);
                    let body = quote! {
                        // A failure inside leaves the outer data as it was. The
                        // copy is made only for an Observer that reads it.
                        let kept = if O::READS_DATA { Some(payload.clone()) } else { None };
                        match #function(&mut payload) {
                            Ok(()) => observer.executed(#label),
                            Err(error) => {
                                if let Some(kept) = kept {
                                    payload = kept;
                                }
                                took(observer, #label, started);
                                return Err(failed(observer, #label, error, &payload));
                            }
                        }
                    };
                    self.watched(&label, body)
                }
            });
        }
        calls
    }

    /// The steps of a nested pipeline as one function. They are not observed,
    /// as the inner run of the live pipeline is not.
    fn nested_function(
        &mut self,
        pipeline: &str,
        contract: &Contract,
        plans: &[StepPlan],
    ) -> syn::Ident {
        let payload = quote!(payload);
        let fail = |error| quote!(return Err(#error););
        let requires = self.checks(pipeline, "requires", &contract.requires, &payload, fail);
        let ensures = self.checks(pipeline, "ensures", &contract.ensures, &payload, fail);
        let mut uses = HashMap::new();
        let body: Vec<TokenStream> = plans
            .iter()
            .map(|plan| match plan {
                StepPlan::Filter(step) => {
                    let label = Self::label(&mut uses, &step.type_name);
                    let f = self.step(&label, step);
                    quote!(#f(payload)?;)
                }
                StepPlan::Valve(_, step) => {
                    let label = Self::label(&mut uses, &step.type_name);
                    let (predicate, filter) = (self.next(), self.step(&label, step));
                    quote!(if #predicate(payload) { #filter(payload)?; })
                }
                StepPlan::Tap(step) => {
                    let label = Self::label(&mut uses, &step.type_name);
                    let t = self.step(&label, step);
                    quote!(let _ = #t(payload);)
                }
                StepPlan::Nested(name, contract, inner) => {
                    let f = self.nested_function(name, contract, inner);
                    quote!(#f(payload)?;)
                }
            })
            .collect();
        let name = format_ident!("cup_nested_{:02}", self.nested.len() + 1);
        let payload_type = &self.payload_type;
        self.nested.push(quote! {
            fn #name(payload: &mut #payload_type) -> Result<(), StepError> {
                #(#requires)*
                #(#body)*
                #(#ensures)*
                Ok(())
            }
        });
        name
    }
}

/// Whether the pipeline or one of its steps has a step contract.
// cup: allow-plain a part of the emit step: a walk of the steps
fn has_contract(contract: &Contract, plans: &[StepPlan]) -> bool {
    !contract.is_empty()
        || plans.iter().any(|plan| match plan {
            StepPlan::Filter(step) | StepPlan::Valve(_, step) | StepPlan::Tap(step) => {
                !step.contract.is_empty()
            }
            StepPlan::Nested(_, contract, inner) => has_contract(contract, inner),
        })
}

/// The error of a step contract, for a module that has one.
// cup: allow-plain a part of the emit step: the text of a type
pub(crate) fn contract_support(contract: &Contract, plans: &[StepPlan]) -> TokenStream {
    if !has_contract(contract, plans) {
        return TokenStream::new();
    }
    quote! {
        #[doc = " A condition of a step contract was false:"]
        #[doc = " `error.downcast_ref::<StepContractError>()`."]
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct StepContractError {
            #[doc = " The label of the step, or of the pipeline."]
            pub step: &'static str,
            #[doc = " `requires` or `ensures`."]
            pub side: &'static str,
            pub condition: &'static str,
        }

        impl std::fmt::Display for StepContractError {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{} {} {}", self.step, self.side, self.condition)
            }
        }

        impl std::error::Error for StepContractError {}

        #[cold]
        fn unmet(step: &'static str, side: &'static str, condition: &'static str) -> StepError {
            Box::new(StepContractError { step, side, condition })
        }
    }
}

/// What a module gives to watch a run: the Observer trait, RunState, and the
/// helper for a failure.
pub(crate) fn support() -> TokenStream {
    quote! {
        #[doc = " Watches a run: the Hooks of compiled code. Implement what you need. `()`"]
        #[doc = " watches nothing and costs nothing."]
        #[allow(dead_code)]
        pub trait Observer<D> {
            #[doc = " `false` when the data is not read, so that no copy is made for it."]
            const READS_DATA: bool = true;
            #[doc = " Before a step, or before the run (`step` is `None`)."]
            fn before(&mut self, _step: Option<&'static str>, _data: &D) {}
            #[doc = " After a step, or after the run (`step` is `None`)."]
            fn after(&mut self, _step: Option<&'static str>, _data: &D) {}
            #[doc = " A step failed: told for the step, then for the run (`step` is `None`)."]
            fn on_error(&mut self, _step: Option<&'static str>, _error: &StepError, _data: &D) {}
            #[doc = " A step ran."]
            fn executed(&mut self, _step: &'static str) {}
            #[doc = " A Valve did not run its Filter."]
            fn skipped(&mut self, _step: &'static str) {}
            #[doc = " A Tap failed. The run goes on."]
            fn tap_error(&mut self, _step: &'static str, _error: StepError) {}
            #[doc = " `true` to time each step. No clock is read when it is `false`."]
            fn timing(&self) -> bool {
                false
            }
            #[doc = " How long a step took, when `timing` is `true`. A Tap is not timed."]
            fn timed(&mut self, _step: &'static str, _time: ::std::time::Duration) {}
        }

        impl<D> Observer<D> for () {
            const READS_DATA: bool = false;
        }

        #[doc = " What happened in one run. It is emptied when a run starts."]
        #[allow(dead_code)]
        #[derive(Debug, Default)]
        pub struct RunState {
            pub executed: Vec<&'static str>,
            pub skipped: Vec<&'static str>,
            pub errors: Vec<(&'static str, StepError)>,
            #[doc = " Set it to time each step."]
            pub timing: bool,
            #[doc = " The time of each step, in order, when `timing` is set."]
            pub timings: Vec<(&'static str, ::std::time::Duration)>,
            #[doc = " The caller's name for the run. A run does not change it."]
            pub trace_id: Option<String>,
        }

        impl<D> Observer<D> for RunState {
            const READS_DATA: bool = false;
            fn before(&mut self, step: Option<&'static str>, _data: &D) {
                if step.is_none() {
                    self.executed.clear();
                    self.skipped.clear();
                    self.errors.clear();
                    self.timings.clear();
                }
            }
            fn timing(&self) -> bool {
                self.timing
            }
            fn timed(&mut self, step: &'static str, time: ::std::time::Duration) {
                self.timings.push((step, time));
            }
            fn executed(&mut self, step: &'static str) {
                self.executed.push(step);
            }
            fn skipped(&mut self, step: &'static str) {
                self.skipped.push(step);
            }
            fn tap_error(&mut self, step: &'static str, error: StepError) {
                self.errors.push((step, error));
            }
        }

        #[doc = " Two observers of one run, such as a RunState and your own."]
        impl<D, A: Observer<D>, B: Observer<D>> Observer<D> for (A, B) {
            const READS_DATA: bool = A::READS_DATA || B::READS_DATA;
            fn before(&mut self, step: Option<&'static str>, data: &D) {
                self.0.before(step, data);
                self.1.before(step, data);
            }
            fn after(&mut self, step: Option<&'static str>, data: &D) {
                self.0.after(step, data);
                self.1.after(step, data);
            }
            fn on_error(&mut self, step: Option<&'static str>, error: &StepError, data: &D) {
                self.0.on_error(step, error, data);
                self.1.on_error(step, error, data);
            }
            fn executed(&mut self, step: &'static str) {
                Observer::<D>::executed(&mut self.0, step);
                Observer::<D>::executed(&mut self.1, step);
            }
            fn skipped(&mut self, step: &'static str) {
                Observer::<D>::skipped(&mut self.0, step);
                Observer::<D>::skipped(&mut self.1, step);
            }
            fn tap_error(&mut self, step: &'static str, error: StepError) {
                let text = error.to_string();
                Observer::<D>::tap_error(&mut self.0, step, error);
                Observer::<D>::tap_error(&mut self.1, step, text.into());
            }
            fn timing(&self) -> bool {
                self.0.timing() || self.1.timing()
            }
            fn timed(&mut self, step: &'static str, time: ::std::time::Duration) {
                self.0.timed(step, time);
                self.1.timed(step, time);
            }
        }

        fn start<D, O: Observer<D>>(observer: &O) -> Option<::std::time::Instant> {
            observer.timing().then(::std::time::Instant::now)
        }

        fn took<D>(
            observer: &mut impl Observer<D>,
            step: &'static str,
            started: Option<::std::time::Instant>,
        ) {
            if let Some(started) = started {
                observer.timed(step, started.elapsed());
            }
        }

        fn failed<D, O: Observer<D>>(
            observer: &mut O,
            step: &'static str,
            error: StepError,
            data: &D,
        ) -> StepError {
            observer.on_error(Some(step), &error, data);
            observer.on_error(None, &error, data);
            error
        }
    }
}
