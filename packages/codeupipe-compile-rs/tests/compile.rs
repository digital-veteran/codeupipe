// The compiler writes the modules of tests/expected/ from the pipelines of
// tests/fixtures/, and refuses each shape that it cannot keep the same, with
// the place. UPDATE_EXPECTED=1 writes the expected files again; review them.
use std::fs;
use std::path::Path;

use codeupipe_compile::compile;

fn expect_module(fixture: &str, pipeline: &str, expected: &str) {
    let written = compile(&[format!("tests/fixtures/{fixture}")], pipeline)
        .unwrap_or_else(|refusal| panic!("{refusal}"));
    let path = format!("tests/expected/{expected}");
    if std::env::var("UPDATE_EXPECTED").is_ok() {
        let old = fs::read_to_string(&path).unwrap_or_default();
        let notice: String = old
            .lines()
            .take_while(|line| {
                line.starts_with("// Modified by") || line.starts_with("// Added by")
            })
            .map(|line| format!("{line}\n"))
            .collect();
        fs::write(&path, notice + &written).unwrap();
    }
    // The code is compared, not its layout: cargo fmt can format the expected file in its own way.
    let same_layout = |text: &str| prettyplease::unparse(&syn::parse_file(text).unwrap());
    assert_eq!(
        same_layout(&written),
        same_layout(&fs::read_to_string(&path).unwrap()),
        "{path}"
    );
}

#[test]
fn the_pricing_pipeline_compiles_to_the_expected_module() {
    expect_module("pricing", "PricingPipeline", "pricing.rs");
}

#[test]
fn the_signup_pipeline_compiles_to_the_expected_module() {
    expect_module("signup", "SignupPipeline", "signup.rs");
}

#[test]
fn the_greet_pipeline_compiles_to_the_expected_module() {
    expect_module("greet", "GreetPipeline", "greet.rs");
}

#[test]
fn lists_nested_objects_and_keys_of_any_value_compile_to_the_expected_module() {
    expect_module("tags", "TagsPipeline", "tags.rs");
}

#[test]
fn the_payload_as_a_whole_compiles_to_the_expected_module() {
    expect_module("ledger", "LedgerPipeline", "ledger.rs");
}

#[test]
fn a_nested_pipeline_compiles_to_its_steps_in_place() {
    expect_module("nested", "CheckoutPipeline", "nested.rs");
}

#[test]
fn copies_of_keys_compile_to_the_expected_module() {
    expect_module("copies", "CopiesPipeline", "copies.rs");
}

#[test]
fn a_key_has_a_plain_type_only_when_each_write_shows_it() {
    let field = |write: &str| {
        let step = format!("use codeupipe::*;\npub struct Step;\nimpl Filter for Step {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        let n = payload.get(\"n\").and_then(Value::as_f64);\n        {write}\n        let _ = payload.get(\"out\").and_then(Value::as_f64);\n        Ok(())\n    }}\n}}\n");
        let module = compile_one(&step, "pipeline.add_filter(Step);").unwrap();
        let line = module.lines().find(|line| line.contains("pub out:"));
        line.unwrap().trim().to_string()
    };
    let numbers = [
        "payload.insert(\"out\", 1);",
        "if let Some(n) = n { payload.insert(\"out\", n * 2.0); }",
        "let Some(n) = n else { return Ok(()) }; payload.insert(\"out\", -n);",
        "let out = n.ok_or(\"no n\")?; payload.insert(\"out\", out);",
        "let out: f64 = other(); payload.insert(\"out\", out);",
        "payload.insert(\"out\", other() as f64);",
        "payload.insert(\"out\", if n.is_some() { 1.0 } else { 2.0 });",
        "payload.insert(\"out\", n.map_or(0.0, |n| n.sqrt()));",
        "match n { Some(n) if n > 1.0 => { payload.insert(\"out\", n); } _ => {} }",
        "payload.merge(&Payload::from_map(Map::from([(\"out\", n.unwrap_or(0.0))])));",
    ];
    for write in numbers {
        assert_eq!(field(write), "pub out: Option<f64>,", "{write}");
    }
    let others = [
        "payload.insert(\"out\", n);",
        "payload.insert(\"out\", other());",
        "payload.insert(\"out\", n.is_some());",
        "let out = 1; payload.insert(\"out\", out);",
        "let out = 1.0; { let out = true; payload.insert(\"out\", out); }",
        "let out = 1.0; for out in [true] { payload.insert(\"out\", out); }",
        "let out = true; if let Some(out) = n { let _ = out; } payload.insert(\"out\", out);",
        "let out = 1.0; [true].iter().for_each(|out| { payload.insert(\"out\", *out); });",
        "let out = 1.0; match n.is_some() { out => { payload.insert(\"out\", out); } }",
        "if let Some(out) = payload.get(\"n\").cloned() { payload.insert(\"out\", out); }",
    ];
    for write in others {
        assert_eq!(field(write), "pub out: Option<Value>,", "{write}");
    }
}

#[test]
fn a_pipeline_nested_in_itself_is_refused() {
    let step = "pub struct Unused;\n";
    assert_refused(
        &refused(step, "pipeline.add_pipeline(Pipeline::named(ThePipeline));"),
        "nested in itself",
        "the_pipeline.rs:5",
    );
}

#[test]
fn a_nested_pipeline_made_in_another_way_is_refused() {
    let step = "pub struct Unused;\n";
    assert_refused(
        &refused(step, "pipeline.add_pipeline(Pipeline::new());"),
        "nested pipeline that is made in another way",
        "the_pipeline.rs:5",
    );
}

/// A project of one step file and a pipeline file, in a new directory. The step is `step` added with `add`.
fn compile_one(step: &str, add: &str) -> Result<String, String> {
    let directory =
        std::env::temp_dir().join(format!("cup-compile-{}-{}", std::process::id(), fastrand()));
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

fn refused(step: &str, add: &str) -> String {
    match compile_one(step, add) {
        Ok(module) => panic!("compiled, and should be refused:\n{module}"),
        Err(refusal) => refusal,
    }
}

/// A number for each project, so that tests that run at the same time have directories of their own.
fn fastrand() -> usize {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

const HOOK: &str = "use codeupipe::Hook;\npub struct LogHook;\nimpl Hook for LogHook {}\n";

const HEAD: &str = "use codeupipe::{Filter, Hook, Payload, Predicate, StepError, Value};\npub struct KeyFilter { key: String }\n";

fn assert_refused(message: &str, what: &str, place: &str) {
    assert!(message.contains(what), "{message}");
    assert!(message.contains(place), "{message}");
}

#[test]
fn a_pipeline_with_a_hook_has_no_plain_run() {
    let written = compile_one(HOOK, "pipeline.use_hook(LogHook);").unwrap();
    assert!(written.contains("pub const SOURCE_HOOKS"), "{written}");
    assert!(written.contains("\"LogHook\""), "{written}");
    assert!(written.contains("pub fn run_observed"), "{written}");
    assert!(!written.contains("pub fn run("), "{written}");
}

#[test]
fn observe_compiles_with_timing_and_is_refused_with_lineage() {
    compile_one("", "pipeline.observe(true, false);").unwrap();
    assert_refused(
        &refused("", "pipeline.observe(true, true);"),
        "lineage",
        "the_pipeline.rs:5",
    );
}

#[test]
fn a_hook_on_a_nested_pipeline_is_refused() {
    let step = format!("{HOOK}pub struct Inner;\nimpl NamedPipeline for Inner {{ fn add_steps(&self, pipeline: &mut Pipeline) {{ pipeline.use_hook(LogHook); }} }}\n");
    assert_refused(
        &refused(&step, "pipeline.add_pipeline(Pipeline::named(Inner));"),
        "A Hook on a nested pipeline",
        "lib.rs:",
    );
}

#[test]
fn a_key_that_is_not_text_in_the_code_is_refused() {
    let step = format!("{HEAD}pub struct AnyFilter;\nimpl Filter for AnyFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        let key = format!(\"k{{}}\", 1);\n        payload.insert(key, 1.0);\n        Ok(())\n    }}\n}}\n");
    assert_refused(
        &refused(&step, "pipeline.add_filter(AnyFilter);"),
        "A key that is not text in the code",
        "lib.rs:7",
    );
}

#[test]
fn a_key_with_two_types_holds_any_value() {
    let step = format!("{HEAD}pub struct AFilter;\nimpl Filter for AFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        payload.insert(\"n\", 1.0);\n        payload.insert(\"n\", true);\n        Ok(())\n    }}\n}}\n");
    let written = compile_one(&step, "pipeline.add_filter(AFilter);").unwrap();
    assert!(written.contains("pub n: Option<Value>"), "{written}");
}

#[test]
fn the_payload_given_to_other_code_is_refused() {
    let step = format!("{HEAD}pub struct PrintFilter;\nimpl Filter for PrintFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        println!(\"{{}}\", size(payload));\n        Ok(())\n    }}\n}}\n");
    assert_refused(
        &refused(&step, "pipeline.add_filter(PrintFilter);"),
        "The Payload given to other code",
        "lib.rs:6",
    );
}

#[test]
fn a_copy_that_is_not_kept_in_a_name_is_refused() {
    let step = format!("{HEAD}pub struct CopyFilter;\nimpl Filter for CopyFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        payload.insert(\"d\", payload.copy().to_dict());\n        Ok(())\n    }}\n}}\n");
    assert_refused(
        &refused(&step, "pipeline.add_filter(CopyFilter);"),
        "not kept in a name",
        "lib.rs:6",
    );
}

#[test]
fn a_merge_of_a_payload_from_elsewhere_is_refused() {
    let step = format!("{HEAD}pub struct JoinFilter;\nimpl Filter for JoinFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        payload.merge(&other());\n        Ok(())\n    }}\n}}\n");
    assert_refused(
        &refused(&step, "pipeline.add_filter(JoinFilter);"),
        "A merge of a Payload that the step did not make",
        "lib.rs:6",
    );
}

#[test]
fn a_read_with_no_type_is_refused() {
    let step = format!("{HEAD}pub struct MatchFilter;\nimpl Filter for MatchFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        let n = match payload.get(\"n\") {{ Some(Value::Number(n)) => *n, _ => 0.0 }};\n        payload.insert(\"n\", n + 1.0);\n        Ok(())\n    }}\n}}\n");
    assert_refused(
        &refused(&step, "pipeline.add_filter(MatchFilter);"),
        "and_then(Value::as_f64)",
        "lib.rs:6",
    );
}

#[test]
fn a_setting_that_the_constructor_computes_is_refused() {
    let step = format!("{HEAD}pub struct HalfFilter {{ rate: f64 }}\nimpl HalfFilter {{\n    pub fn new(rate: f64) -> Self {{\n        HalfFilter {{ rate: rate / 2.0 }}\n    }}\n}}\nimpl Filter for HalfFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        payload.insert(\"rate\", self.rate);\n        Ok(())\n    }}\n}}\n");
    assert_refused(
        &refused(&step, "pipeline.add_filter(HalfFilter::new(1.0));"),
        "computes its setting",
        "lib.rs:6",
    );
}

#[test]
fn a_setting_that_is_not_a_literal_is_refused() {
    let step = format!("{HEAD}pub struct RateFilter {{ rate: f64 }}\nimpl RateFilter {{\n    pub fn new(rate: f64) -> Self {{\n        RateFilter {{ rate }}\n    }}\n}}\nimpl Filter for RateFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        payload.insert(\"rate\", self.rate);\n        Ok(())\n    }}\n}}\n");
    assert_refused(
        &refused(
            &step,
            "let rate = 0.5;\n        pipeline.add_filter(RateFilter::new(rate));",
        ),
        "not a literal",
        "the_pipeline.rs:6",
    );
}

#[test]
fn a_step_with_no_source_is_refused() {
    let step = HEAD.to_string();
    assert_refused(
        &refused(&step, "pipeline.add_filter(ElsewhereFilter);"),
        "ElsewhereFilter",
        "the_pipeline.rs:5",
    );
}

#[test]
fn a_step_that_calls_a_method_of_its_own_is_refused() {
    let step = format!("{HEAD}pub struct HelpFilter;\nimpl HelpFilter {{\n    fn rate(&self) -> f64 {{ 0.5 }}\n}}\nimpl Filter for HelpFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{\n        payload.insert(\"rate\", self.rate());\n        Ok(())\n    }}\n}}\n");
    assert_refused(
        &refused(&step, "pipeline.add_filter(HelpFilter);"),
        "self.rate()",
        "lib.rs:9",
    );
}

#[test]
fn the_compiler_refuses_a_pipeline_that_is_not_there() {
    let message = compile(&["tests/fixtures/pricing".to_string()], "NoSuchPipeline")
        .unwrap_err()
        .to_string();
    assert!(message.contains("NoSuchPipeline"), "{message}");
    assert!(Path::new("tests/fixtures/pricing").exists());
}

#[test]
fn an_async_step_is_refused() {
    let step = "use codeupipe::{AsyncFilter, Payload, StepFuture};\npub struct WaitFilter;\nimpl AsyncFilter for WaitFilter {\n    fn call<'a>(&'a self, _payload: &'a mut Payload) -> StepFuture<'a> { Box::pin(async { Ok(()) }) }\n}\n";
    assert_refused(
        &refused(step, "pipeline.add_filter(WaitFilter);"),
        "An async step, `WaitFilter`",
        "the_pipeline.rs:",
    );
}

#[test]
fn an_async_hook_is_refused() {
    let hook = "use codeupipe::AsyncHook;\npub struct WaitHook;\nimpl AsyncHook for WaitHook {}\n";
    assert_refused(
        &refused(hook, "pipeline.use_hook(WaitHook);"),
        "An async Hook, `WaitHook`",
        "lib.rs:",
    );
}

#[test]
fn a_key_predicate_that_the_compiler_cannot_read_is_refused() {
    let step = format!("{HEAD}pub struct AnyFilter;\nimpl Filter for AnyFilter {{\n    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {{ payload.insert(\"m\", true); Ok(()) }}\n}}\n");
    for (question, what) in [
        ("KeyPredicate::new(name(), None)", "whose key is not text"),
        (
            "KeyPredicate::new(\"a\", kind())",
            "whose type is not written",
        ),
        ("KeyPredicate::new(\"a\")", "takes a key and a type"),
    ] {
        assert_refused(
            &refused(
                &step,
                &format!("pipeline.add_valve({question}, AnyFilter);"),
            ),
            what,
            "the_pipeline.rs:",
        );
    }
}
