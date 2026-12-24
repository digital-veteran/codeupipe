// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The modules of the async pipelines in fixtures/async_steps: one test for
// each shape. The expected files are written with UPDATE_EXPECTED=1, as
// tests/compile.rs does; review them.
use std::fs;

use codeupipe_compile::compile;

/// Compiles `pipeline` of the async fixtures, and checks it against `expected`.
fn expect_module(pipeline: &str, expected: &str) -> String {
    let written = compile(&["tests/fixtures/async_steps".to_string()], pipeline)
        .unwrap_or_else(|refusal| panic!("{refusal}"));
    let path = format!("tests/expected/{expected}");
    if std::env::var("UPDATE_EXPECTED").is_ok() {
        fs::write(&path, &written).unwrap();
    }
    let same_layout = |text: &str| prettyplease::unparse(&syn::parse_file(text).unwrap());
    assert_eq!(
        same_layout(&written),
        same_layout(&fs::read_to_string(&path).unwrap()),
        "{path}"
    );
    written
}

/// Each shape has the async entry points, and no sync `run` or `run_observed`.
fn assert_async_entry(module: &str) {
    // The observer is Send and Sync, and its methods give a Send future, as the runtime's AsyncHook does.
    assert!(
        module.contains("pub trait AsyncObserver<D>: Send + Sync {"),
        "{module}"
    );
    assert!(
        module.contains("Box<dyn ::std::future::Future<Output = ()> + Send + 'a>"),
        "{module}"
    );
    assert!(module.contains("pub async fn run_async("), "{module}");
    assert!(
        module.contains("pub async fn run_observed_async<"),
        "{module}"
    );
    assert!(!module.contains("pub fn run("), "{module}");
    assert!(!module.contains("pub fn run_observed<"), "{module}");
}

#[test]
fn an_async_filter_is_awaited_and_a_sync_one_is_not() {
    let module = expect_module("AsyncFilterPipeline", "async_filter.rs");
    assert_async_entry(&module);
    assert!(
        module.contains("async fn cup_02_double_async(payload: &mut AsyncFilterData)"),
        "{module}"
    );
    assert!(
        module.contains("match cup_02_double_async(&mut payload).await {"),
        "{module}"
    );
    assert!(
        module.contains("match cup_01_add_one(&mut payload) {"),
        "{module}"
    );
    assert!(
        module.contains("observer.before(None, &payload).await;"),
        "{module}"
    );
}

#[test]
fn an_async_tap_is_awaited_and_its_failure_is_recorded_not_raised() {
    let module = expect_module("AsyncTapPipeline", "async_tap.rs");
    assert_async_entry(&module);
    assert!(
        module.contains("if let Err(error) = cup_02_audit_async(&payload).await {"),
        "{module}"
    );
    assert!(
        module.contains("observer.tap_error(\"AuditAsync\", error);"),
        "{module}"
    );
}

#[test]
fn a_valve_around_an_async_filter_asks_the_sync_predicate_then_awaits_the_filter() {
    let module = expect_module("AsyncValvePipeline", "async_valve.rs");
    assert_async_entry(&module);
    assert!(
        module.contains("if cup_01_when_is_small(&payload) {"),
        "{module}"
    );
    assert!(
        module.contains("match cup_01_double_async(&mut payload).await {"),
        "{module}"
    );
    assert!(
        module.contains("observer.skipped(\"DoubleAsync\");"),
        "{module}"
    );
}

#[test]
fn a_nested_pipeline_with_an_async_step_is_an_async_function() {
    let module = expect_module("AsyncNestedPipeline", "async_nested.rs");
    assert_async_entry(&module);
    assert!(
        module.contains("async fn cup_nested_01(payload: &mut AsyncNestedData)"),
        "{module}"
    );
    assert!(
        module.contains("match cup_nested_01(&mut payload).await {"),
        "{module}"
    );
}

#[test]
fn an_async_hook_makes_the_run_async_with_an_observer_that_waits() {
    let module = expect_module("AsyncHookPipeline", "async_hook.rs");
    assert!(
        module.contains("pub const SOURCE_HOOKS: &[&str] = &[\"LogAsyncHook\"];"),
        "{module}"
    );
    assert!(
        module.contains("pub async fn run_observed_async<O: AsyncObserver<AsyncHookData>>("),
        "{module}"
    );
    assert!(!module.contains("pub async fn run_async("), "{module}");
    assert!(!module.contains("pub fn run_observed<"), "{module}");
}

#[test]
fn an_async_step_with_a_step_contract_checks_in_an_async_function() {
    let module = expect_module("AsyncContractPipeline", "async_contract.rs");
    assert_async_entry(&module);
    assert!(
        module.contains("async fn cup_01_checked_async_checked("),
        "{module}"
    );
    assert!(
        module.contains("cup_01_checked_async(payload).await"),
        "{module}"
    );
    assert!(
        module.contains("if !cup_01_requires_1_key_predicate(payload) {"),
        "{module}"
    );
}

#[test]
fn a_pipeline_of_sync_steps_has_no_async_code() {
    let module = compile(&["tests/fixtures/pricing".to_string()], "PricingPipeline").unwrap();
    assert!(!module.contains("async"), "{module}");
    assert!(!module.contains(".await"), "{module}");
    assert!(module.contains("pub fn run("), "{module}");
}

/// A project of one step file and a pipeline file, in a new directory.
fn compile_one(step: &str, add: &str) -> Result<String, String> {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let number = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let directory =
        std::env::temp_dir().join(format!("cup-compile-async-{}-{number}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("lib.rs"), step).unwrap();
    fs::write(
        directory.join("the_pipeline.rs"),
        format!("use codeupipe::{{NamedPipeline, Pipeline}};\npub struct ThePipeline;\nimpl NamedPipeline for ThePipeline {{\n    fn add_steps(&self, pipeline: &mut Pipeline) {{\n        {add}\n    }}\n}}\n"),
    )
    .unwrap();
    let out = compile(&[directory.to_string_lossy().to_string()], "ThePipeline");
    fs::remove_dir_all(&directory).unwrap();
    out.map_err(|refusal| refusal.to_string())
}

#[test]
fn an_async_step_that_is_not_a_box_pin_of_a_future_is_refused() {
    let step = "use codeupipe::*;\npub struct Waits;\nimpl AsyncFilter for Waits {\n    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {\n        let future = async move { payload.insert(\"a\", 1.0); Ok(()) };\n        Box::pin(future)\n    }\n}\n";
    let message = compile_one(step, "pipeline.add_filter(Waits);").unwrap_err();
    assert!(
        message.contains("not written as Box::pin(async { ... })"),
        "{message}"
    );
    assert!(message.contains("lib.rs:"), "{message}");
}

#[test]
fn a_valve_around_an_async_predicate_is_refused_as_the_runtime_has_none() {
    // The runtime's Valve takes a Predicate, which is sync: an async one is not a Predicate.
    let step = "use codeupipe::*;\npub struct Waits;\nimpl AsyncFilter for Waits {\n    fn call<'a>(&'a self, payload: &'a mut Payload) -> StepFuture<'a> {\n        Box::pin(async move { payload.insert(\"a\", 1.0); Ok(()) })\n    }\n}\npub struct Asks;\nimpl AsyncFilter for Asks {\n    fn call<'a>(&'a self, _payload: &'a mut Payload) -> StepFuture<'a> {\n        Box::pin(async { Ok(()) })\n    }\n}\n";
    let message = compile_one(step, "pipeline.add_valve(Asks, Waits);").unwrap_err();
    assert!(message.contains("impl Predicate for Asks"), "{message}");
}
