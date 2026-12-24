// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use std::collections::HashMap;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::lowered_step::LoweredStep;
use crate::resolve_pipeline_filter::ResolvePipelineFilter;
use crate::step::StepPlan;

/// `.await` when the call is async, and nothing when it is not.
// cup: allow-plain a part of the emit step: the tokens of one call
pub(crate) fn dot_await(asynchronous: bool) -> TokenStream {
    if asynchronous {
        quote!(.await)
    } else {
        TokenStream::new()
    }
}

/// The calls of `run_observed`, with what an Observer is told around each
/// one, in the order of the live pipeline.
pub(crate) struct Calls<'a> {
    lowered: std::slice::Iter<'a, LoweredStep>,
    /// One function for each nested pipeline, and the type of its parameter.
    pub(crate) nested: Vec<TokenStream>,
    payload_type: TokenStream,
    /// True in a module that runs with `run_observed_async`: the Observer is awaited, and an async step is.
    asynchronous: bool,
}

// cup: allow-plain a part of the emit step: it writes the calls
impl<'a> Calls<'a> {
    pub(crate) fn new(
        functions: &'a [LoweredStep],
        payload_type: TokenStream,
        asynchronous: bool,
    ) -> Self {
        Calls {
            lowered: functions.iter(),
            nested: Vec::new(),
            payload_type,
            asynchronous,
        }
    }

    fn next(&mut self) -> syn::Ident {
        let lowered = self.lowered.next().expect("a function for each step");
        format_ident!("{}", lowered.name)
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
    fn gated(&self, label: &str, call: TokenStream) -> TokenStream {
        let wait = dot_await(self.asynchronous);
        quote! {
            match #call {
                Ok(()) => observer.executed(#label),
                Err(error) => {
                    took(observer, #label, started);
                    return Err(failed(observer, #label, error, &payload) #wait);
                }
            }
        }
    }

    /// A step that is told of and timed: the time starts before `before` and
    /// ends after `after`, as in the live pipeline. A Tap is not timed.
    fn watched(&self, label: &str, body: TokenStream) -> TokenStream {
        let payload_type = &self.payload_type;
        let wait = dot_await(self.asynchronous);
        quote! {
            let started = start::<#payload_type, O>(observer);
            observer.before(Some(#label), &payload) #wait;
            #body
            observer.after(Some(#label), &payload) #wait;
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
                    let tap = self.next();
                    let wait = dot_await(step.asynchronous);
                    quote! {
                        if let Err(error) = #tap(&payload) #wait {
                            observer.tap_error(#label, error);
                        }
                        observer.executed(#label);
                    }
                }
                StepPlan::Filter(step) => {
                    let label = Self::label(&mut uses, &step.type_name);
                    let filter = self.next();
                    let wait = dot_await(step.asynchronous);
                    let call = self.gated(&label, quote!(#filter(&mut payload) #wait));
                    self.watched(&label, call)
                }
                StepPlan::Valve(_, step) => {
                    let label = Self::label(&mut uses, &step.type_name);
                    let predicate = self.next();
                    let filter = self.next();
                    let wait = dot_await(step.asynchronous);
                    let call = self.gated(&label, quote!(#filter(&mut payload) #wait));
                    let body = quote! {
                        if #predicate(&payload) {
                            #call
                        } else {
                            observer.skipped(#label);
                        }
                    };
                    self.watched(&label, body)
                }
                StepPlan::Nested(name, inner) => {
                    let label = Self::label(&mut uses, name);
                    let function = self.nested_function(inner);
                    let wait = dot_await(ResolvePipelineFilter::waits(inner));
                    let wait_failed = dot_await(self.asynchronous);
                    let body = quote! {
                        // A failure inside leaves the outer data as it was. The
                        // copy is made only for an Observer that reads it.
                        let kept = if O::READS_DATA { Some(payload.clone()) } else { None };
                        match #function(&mut payload) #wait {
                            Ok(()) => observer.executed(#label),
                            Err(error) => {
                                if let Some(kept) = kept {
                                    payload = kept;
                                }
                                took(observer, #label, started);
                                return Err(failed(observer, #label, error, &payload) #wait_failed);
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
    fn nested_function(&mut self, plans: &[StepPlan]) -> syn::Ident {
        let body: Vec<TokenStream> = plans
            .iter()
            .map(|plan| match plan {
                StepPlan::Filter(step) => {
                    let f = self.next();
                    let wait = dot_await(step.asynchronous);
                    quote!(#f(payload)#wait?;)
                }
                StepPlan::Valve(_, step) => {
                    let predicate = self.next();
                    let filter = self.next();
                    let wait = dot_await(step.asynchronous);
                    quote!(if #predicate(payload) { #filter(payload)#wait?; })
                }
                StepPlan::Tap(step) => {
                    let t = self.next();
                    let wait = dot_await(step.asynchronous);
                    quote!(let _ = #t(payload)#wait;)
                }
                StepPlan::Nested(_, inner) => {
                    let f = self.nested_function(inner);
                    let wait = dot_await(ResolvePipelineFilter::waits(inner));
                    quote!(#f(payload)#wait?;)
                }
            })
            .collect();
        let name = format_ident!("cup_nested_{:02}", self.nested.len() + 1);
        let payload_type = &self.payload_type;
        let asyncness = ResolvePipelineFilter::waits(plans).then(|| quote!(async));
        self.nested.push(quote! {
            #asyncness fn #name(payload: &mut #payload_type) -> Result<(), StepError> {
                #(#body)*
                Ok(())
            }
        });
        name
    }
}

/// What a module gives to watch a run: `RunState`, which records each step. Both kinds of Observer use it.
fn run_state() -> TokenStream {
    quote! {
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

    }
}

/// What a module gives to watch a run: the Observer trait, RunState, and the
/// helper for a failure. An async module has the AsyncObserver instead.
// cup: allow-plain the text of a module: the support that it gives to watch a run
pub(crate) fn support(asynchronous: bool) -> TokenStream {
    if asynchronous {
        return support_async();
    }
    let run_state = run_state();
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

        #run_state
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

/// The support of an async module: an AsyncObserver, whose Hooks are awaited,
/// and the same RunState. Each method gives a boxed future that is `Send`, as
/// the runtime's AsyncHook does, so a run with a generic observer is `Send`
/// too. `start` and `took` read the clock as the sync support does.
fn support_async() -> TokenStream {
    let run_state = run_state();
    quote! {
        #[doc = " The future of an AsyncObserver method. It is `Send`, so that a run is too."]
        pub type ObserverFuture<'a> = ::std::pin::Pin<Box<dyn ::std::future::Future<Output = ()> + Send + 'a>>;

        #[doc = " Watches an async run: the Hooks of compiled code, which wait. Implement what you need."]
        #[doc = " `()` watches nothing and costs nothing. An observer is `Send` and `Sync`, as an AsyncHook is."]
        #[allow(dead_code)]
        pub trait AsyncObserver<D>: Send + Sync {
            #[doc = " `false` when the data is not read, so that no copy is made for it."]
            const READS_DATA: bool = true;
            #[doc = " Before a step, or before the run (`step` is `None`)."]
            fn before<'a>(&'a mut self, _step: Option<&'static str>, _data: &'a D) -> ObserverFuture<'a> {
                Box::pin(async {})
            }
            #[doc = " After a step, or after the run (`step` is `None`)."]
            fn after<'a>(&'a mut self, _step: Option<&'static str>, _data: &'a D) -> ObserverFuture<'a> {
                Box::pin(async {})
            }
            #[doc = " A step failed: told for the step, then for the run (`step` is `None`)."]
            fn on_error<'a>(
                &'a mut self,
                _step: Option<&'static str>,
                _error: &'a StepError,
                _data: &'a D,
            ) -> ObserverFuture<'a> {
                Box::pin(async {})
            }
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

        impl<D> AsyncObserver<D> for () {
            const READS_DATA: bool = false;
        }

        #run_state

        #[allow(dead_code)]
        impl<D> AsyncObserver<D> for RunState {
            const READS_DATA: bool = false;
            fn before<'a>(&'a mut self, step: Option<&'static str>, _data: &'a D) -> ObserverFuture<'a> {
                Box::pin(async move {
                    if step.is_none() {
                        self.executed.clear();
                        self.skipped.clear();
                        self.errors.clear();
                        self.timings.clear();
                    }
                })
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
        impl<D: Sync, A: AsyncObserver<D>, B: AsyncObserver<D>> AsyncObserver<D> for (A, B) {
            const READS_DATA: bool = A::READS_DATA || B::READS_DATA;
            fn before<'a>(&'a mut self, step: Option<&'static str>, data: &'a D) -> ObserverFuture<'a> {
                Box::pin(async move {
                    self.0.before(step, data).await;
                    self.1.before(step, data).await;
                })
            }
            fn after<'a>(&'a mut self, step: Option<&'static str>, data: &'a D) -> ObserverFuture<'a> {
                Box::pin(async move {
                    self.0.after(step, data).await;
                    self.1.after(step, data).await;
                })
            }
            fn on_error<'a>(
                &'a mut self,
                step: Option<&'static str>,
                error: &'a StepError,
                data: &'a D,
            ) -> ObserverFuture<'a> {
                Box::pin(async move {
                    self.0.on_error(step, error, data).await;
                    self.1.on_error(step, error, data).await;
                })
            }
            fn executed(&mut self, step: &'static str) {
                AsyncObserver::<D>::executed(&mut self.0, step);
                AsyncObserver::<D>::executed(&mut self.1, step);
            }
            fn skipped(&mut self, step: &'static str) {
                AsyncObserver::<D>::skipped(&mut self.0, step);
                AsyncObserver::<D>::skipped(&mut self.1, step);
            }
            fn tap_error(&mut self, step: &'static str, error: StepError) {
                let text = error.to_string();
                AsyncObserver::<D>::tap_error(&mut self.0, step, error);
                AsyncObserver::<D>::tap_error(&mut self.1, step, text.into());
            }
            fn timing(&self) -> bool {
                self.0.timing() || self.1.timing()
            }
            fn timed(&mut self, step: &'static str, time: ::std::time::Duration) {
                self.0.timed(step, time);
                self.1.timed(step, time);
            }
        }

        fn start<D, O: AsyncObserver<D>>(observer: &O) -> Option<::std::time::Instant> {
            observer.timing().then(::std::time::Instant::now)
        }

        fn took<D>(
            observer: &mut impl AsyncObserver<D>,
            step: &'static str,
            started: Option<::std::time::Instant>,
        ) {
            if let Some(started) = started {
                observer.timed(step, started.elapsed());
            }
        }

        async fn failed<D, O: AsyncObserver<D>>(
            observer: &mut O,
            step: &'static str,
            error: StepError,
            data: &D,
        ) -> StepError {
            observer.on_error(Some(step), &error, data).await;
            observer.on_error(None, &error, data).await;
            error
        }
    }
}
