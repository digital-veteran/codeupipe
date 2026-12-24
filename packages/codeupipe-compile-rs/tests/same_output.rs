// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
// The compiled modules in tests/expected/ give the output of the pipelines
// that they come from: the same keys and values, and the same error.
#[path = "fixtures/copies/mod.rs"]
mod copies;
#[path = "expected/copies.rs"]
mod copies_compiled;
#[path = "fixtures/greet/mod.rs"]
mod greet;
#[path = "expected/greet.rs"]
mod greet_compiled;
#[path = "fixtures/ledger/mod.rs"]
mod ledger;
#[path = "expected/ledger.rs"]
mod ledger_compiled;
#[path = "fixtures/nested/mod.rs"]
mod nested;
#[path = "expected/nested.rs"]
mod nested_compiled;
#[path = "fixtures/pricing/mod.rs"]
mod pricing;
#[path = "expected/pricing.rs"]
mod pricing_compiled;
#[path = "fixtures/signup/mod.rs"]
mod signup;
#[path = "expected/signup.rs"]
mod signup_compiled;
#[path = "fixtures/tags/mod.rs"]
mod tags;
#[path = "expected/tags.rs"]
mod tags_compiled;

use codeupipe::{Payload, Pipeline, Value};

fn text(payload: &Payload, key: &str) -> Option<String> {
    payload.get(key).and_then(Value::as_str).map(String::from)
}

#[test]
fn the_compiled_pricing_gives_the_output_of_the_pipeline() {
    let pipeline = Pipeline::named(pricing::pricing_pipeline::PricingPipeline);
    let inputs = [
        (Some(100.0), Some(12.0)),
        (Some(100.0), Some(3.0)),
        (Some(19.99), Some(10.0)),
        (Some(-5.0), Some(50.0)),
        (None, None),
        (Some(7.5), None),
    ];
    for (price, qty) in inputs {
        let mut payload = Payload::new();
        if let Some(price) = price {
            payload.insert("price", price);
        }
        if let Some(qty) = qty {
            payload.insert("qty", qty);
        }
        let data = pricing_compiled::PricingData {
            price,
            qty,
            bulk: None,
        };
        let dynamic = pipeline.run(&payload).map_err(|error| error.to_string());
        let compiled = pricing_compiled::run(&data).map_err(|error| error.to_string());
        let dynamic = dynamic.map(|out| pricing_compiled::PricingData {
            price: out.get("price").and_then(Value::as_f64),
            qty: out.get("qty").and_then(Value::as_f64),
            bulk: out.get("bulk").and_then(Value::as_bool),
        });
        assert_eq!(compiled, dynamic, "price {price:?}, qty {qty:?}");
    }
}

#[test]
fn the_compiled_signup_gives_the_output_of_the_pipeline_and_the_same_error() {
    let pipeline = Pipeline::named(signup::signup_pipeline::SignupPipeline);
    // The caller can give each key, also the ones that a step writes.
    let inputs = [
        (Some("  Ada@Example.COM "), Some("SAVE5"), None, None),
        (Some("bob@example.com"), None, None, None),
        (Some("bob@example.com"), None, Some("hi"), Some(2.0)),
        (Some("cy@example.com"), Some("SAVE5"), Some("hi"), Some(2.0)),
        (Some("   "), Some("X"), None, None),
        (None, None, None, None),
    ];
    for (email, coupon, message, discount) in inputs {
        let mut payload = Payload::new();
        if let Some(email) = email {
            payload.insert("email", email);
        }
        if let Some(coupon) = coupon {
            payload.insert("coupon", coupon);
        }
        if let Some(message) = message {
            payload.insert("message", message);
        }
        if let Some(discount) = discount {
            payload.insert("discount", discount);
        }
        let data = signup_compiled::SignupData {
            email: email.map(String::from),
            coupon: coupon.map(signup_compiled::Value::from),
            message: message.map(String::from),
            discount,
            ..Default::default()
        };
        let dynamic = pipeline.run(&payload).map_err(|error| error.to_string());
        let compiled = signup_compiled::run(&data).map_err(|error| error.to_string());
        let dynamic = dynamic.map(|out| signup_compiled::SignupData {
            email: text(&out, "email"),
            welcome: out.get("welcome").and_then(Value::as_bool),
            message: text(&out, "message"),
            coupon: text(&out, "coupon").map(signup_compiled::Value::from),
            discount: out.get("discount").and_then(Value::as_f64),
        });
        assert_eq!(
            compiled, dynamic,
            "email {email:?}, coupon {coupon:?}, message {message:?}, discount {discount:?}"
        );
    }
}

#[test]
fn the_compiled_greet_gives_back_the_callers_text_that_no_step_writes() {
    let pipeline = Pipeline::named(greet::greet_pipeline::GreetPipeline);
    let inputs = [
        (Some("  Ada  "), Some("yes"), None),
        // The Valve writes over the caller's note.
        (Some("  Ada  "), Some("yes"), Some("an old note")),
        // The Valve does not run: the caller's note is given back.
        (Some("Bob"), None, Some("table 4")),
        (Some("Bob"), None, None),
        (None, None, None),
    ];
    for (name, vip, note) in inputs {
        let mut payload = Payload::new();
        for (key, value) in [("name", name), ("vip", vip), ("note", note)] {
            if let Some(value) = value {
                payload.insert(key, value);
            }
        }
        let data = greet_compiled::GreetData {
            name: name.map(String::from),
            vip: vip.map(greet_compiled::Value::from),
            note: note.map(String::from),
            badge: None,
        };
        let dynamic = pipeline.run(&payload).map_err(|error| error.to_string());
        let compiled = greet_compiled::run(&data).map_err(|error| error.to_string());
        let dynamic = dynamic.map(|out| greet_compiled::GreetData {
            name: text(&out, "name"),
            vip: text(&out, "vip").map(greet_compiled::Value::from),
            note: text(&out, "note"),
            badge: text(&out, "badge"),
        });
        assert_eq!(
            compiled, dynamic,
            "name {name:?}, vip {vip:?}, note {note:?}"
        );
    }
}

#[test]
fn the_input_is_not_changed() {
    let data = pricing_compiled::PricingData {
        price: Some(100.0),
        qty: Some(12.0),
        bulk: None,
    };
    let before = data.clone();
    pricing_compiled::run(&data).unwrap();
    assert_eq!(data, before);
}

#[test]
fn the_compiled_nested_pipeline_gives_the_output_of_the_pipeline_and_the_same_error() {
    let pipeline = Pipeline::named(nested::checkout_pipeline::CheckoutPipeline);
    for price in [Some(100.0), Some(0.0), Some(-8.0), None] {
        let mut payload = Payload::new();
        if let Some(price) = price {
            payload.insert("price", price);
        }
        let data = nested_compiled::CheckoutData { price };
        let dynamic = pipeline
            .run(&payload)
            .map(|out| nested_compiled::CheckoutData {
                price: out.get("price").and_then(Value::as_f64),
            })
            .map_err(|error| error.to_string());
        let compiled = nested_compiled::run(&data).map_err(|error| error.to_string());
        assert_eq!(compiled, dynamic, "price {price:?}");
    }
}

type Events = Vec<String>;

struct RecordHook(std::sync::Arc<std::sync::Mutex<Events>>);

impl codeupipe::Hook for RecordHook {
    fn before(&self, step: Option<&str>, payload: &Payload) {
        let price = payload.get("price").and_then(Value::as_f64);
        self.0
            .lock()
            .unwrap()
            .push(format!("before {step:?} {price:?}"));
    }
    fn after(&self, step: Option<&str>, payload: &Payload) {
        let price = payload.get("price").and_then(Value::as_f64);
        self.0
            .lock()
            .unwrap()
            .push(format!("after {step:?} {price:?}"));
    }
    fn on_error(&self, step: Option<&str>, _error: &codeupipe::StepError, payload: &Payload) {
        let price = payload.get("price").and_then(Value::as_f64);
        self.0
            .lock()
            .unwrap()
            .push(format!("error {step:?} {price:?}"));
    }
}

#[derive(Default)]
struct RecordObserver(Events);

impl nested_compiled::Observer<nested_compiled::CheckoutData> for RecordObserver {
    fn before(&mut self, step: Option<&'static str>, data: &nested_compiled::CheckoutData) {
        self.0.push(format!("before {step:?} {:?}", data.price));
    }
    fn after(&mut self, step: Option<&'static str>, data: &nested_compiled::CheckoutData) {
        self.0.push(format!("after {step:?} {:?}", data.price));
    }
    fn on_error(
        &mut self,
        step: Option<&'static str>,
        _error: &nested_compiled::StepError,
        data: &nested_compiled::CheckoutData,
    ) {
        self.0.push(format!("error {step:?} {:?}", data.price));
    }
}

#[test]
fn a_compiled_run_tells_an_observer_what_the_pipeline_tells_a_hook_and_state() {
    // -8 fails inside the nested pipeline, after its first step has written.
    for price in [Some(100.0), Some(-8.0), None] {
        let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut pipeline = Pipeline::named(nested::checkout_pipeline::CheckoutPipeline);
        pipeline.use_hook(RecordHook(events.clone()));
        let mut payload = Payload::new();
        if let Some(price) = price {
            payload.insert("price", price);
        }
        let dynamic_failed = pipeline.run(&payload).is_err();
        let state = pipeline.state();

        let mut observer = (
            nested_compiled::RunState::default(),
            RecordObserver::default(),
        );
        let data = nested_compiled::CheckoutData { price };
        let compiled_failed = nested_compiled::run_observed(&data, &mut observer).is_err();

        assert_eq!(compiled_failed, dynamic_failed, "price {price:?}");
        assert_eq!(observer.1 .0, *events.lock().unwrap(), "price {price:?}");
        assert_eq!(observer.0.executed, state.executed(), "price {price:?}");
        assert_eq!(observer.0.skipped, state.skipped(), "price {price:?}");
    }
}

#[test]
fn a_compiled_run_keeps_the_error_of_a_tap() {
    let mut state = pricing_compiled::RunState::default();
    let data = pricing_compiled::PricingData {
        price: Some(-5.0),
        qty: Some(1.0),
        bulk: None,
    };
    pricing_compiled::run_observed(&data, &mut state).unwrap();
    assert_eq!(state.executed, ["DiscountFilter", "AuditTap"]);
    assert_eq!(state.skipped, ["MarkBulkFilter"]);
    assert_eq!(state.errors[0].0, "AuditTap");
}

/// A value of the runtime as the value of a compiled module.
fn tagged(value: &Value) -> tags_compiled::Value {
    use tags_compiled::Value as Compiled;
    match value {
        Value::Null => Compiled::Null,
        Value::Bool(v) => Compiled::Bool(*v),
        Value::Number(v) => Compiled::Number(*v),
        Value::String(v) => Compiled::String(v.clone()),
        Value::List(v) => Compiled::List(v.iter().map(tagged).collect()),
        Value::Map(v) => {
            let mut map = tags_compiled::Map::new();
            for (key, value) in v.iter() {
                map.insert(key, tagged(value));
            }
            Compiled::Map(map)
        }
    }
}

#[test]
fn the_compiled_tags_gives_the_output_of_the_pipeline_for_any_value() {
    let pipeline = Pipeline::named(tags::tags_pipeline::TagsPipeline);
    let list = Value::List(vec![Value::from("a"), Value::from(2)]);
    let inputs = [
        (Some(list.clone()), Some(Value::from("ada")), None),
        (Some(list), None, Some(Value::from("hi"))),
        (None, Some(Value::Null), Some(Value::Null)),
        (Some(Value::from("not a list")), Some(Value::from(7)), None),
        (None, None, None),
    ];
    for (tag_list, owner, note) in inputs {
        let mut payload = Payload::new();
        for (key, value) in [("tags", &tag_list), ("owner", &owner), ("note", &note)] {
            if let Some(value) = value {
                payload.insert(key, value.clone());
            }
        }
        let data = tags_compiled::TagsData {
            tags: tag_list.as_ref().map(tagged),
            owner: owner.as_ref().map(tagged),
            note: note.as_ref().map(tagged),
            ..Default::default()
        };
        let dynamic = pipeline.run(&payload).unwrap();
        let read = |key: &str| dynamic.get(key).map(tagged);
        let expected = tags_compiled::TagsData {
            tags: read("tags"),
            owner: read("owner"),
            count: read("count"),
            first_run: dynamic.get("first_run").and_then(Value::as_f64),
            note: read("note"),
            noted: dynamic.get("noted").and_then(Value::as_bool),
            summary: read("summary"),
            copy: read("copy"),
        };
        assert_eq!(tags_compiled::run(&data).unwrap(), expected);
    }
}

#[test]
fn a_copied_key_keeps_its_type_whatever_type_a_later_step_reads() {
    let pipeline = Pipeline::named(copies::copies_pipeline::CopiesPipeline);
    let inputs = [
        (Some(2.5), Some(true), Some("hi")),
        (Some(0.0), Some(false), Some("7")),
        (None, Some(true), Some("")),
        (Some(1.0), None, Some("hi")),
        (Some(1.0), Some(true), None),
    ];
    for (number, flag, text) in inputs {
        let mut payload = Payload::new();
        if let Some(number) = number {
            payload.insert("number", number);
        }
        if let Some(flag) = flag {
            payload.insert("flag", flag);
        }
        if let Some(text) = text {
            payload.insert("text", text);
        }
        let data = copies_compiled::CopiesData {
            number,
            flag,
            text: text.map(String::from),
            ..Default::default()
        };
        // The printed values show the type of each one: 1 is not true, and "7" is not 7.
        let live = pipeline.run(&payload).map_err(|error| error.to_string());
        let compiled = copies_compiled::run(&data).map_err(|error| error.to_string());
        let (live, compiled) = match (live, compiled) {
            (Ok(live), Ok(compiled)) => (live, compiled),
            (live, compiled) => {
                assert_eq!(live.err(), compiled.err());
                continue;
            }
        };
        macro_rules! same {
            ($($key:ident),*) => {
                $(assert_eq!(
                    format!("{:?}", compiled.$key.map(copies_compiled::Value::from)),
                    format!("{:?}", live.get(stringify!($key))),
                    "{} of {number:?}, {flag:?}, {text:?}",
                    stringify!($key)
                );)*
            };
        }
        same!(
            whole_number_as_number,
            whole_number_as_flag,
            whole_number_as_text,
            whole_flag_as_number,
            whole_flag_as_flag,
            whole_flag_as_text,
            whole_text_as_number,
            whole_text_as_flag,
            whole_text_as_text,
            typed_number_as_number,
            typed_number_as_flag,
            typed_number_as_text,
            typed_flag_as_number,
            typed_flag_as_flag,
            typed_flag_as_text,
            typed_text_as_number,
            typed_text_as_flag,
            typed_text_as_text,
            saw_whole,
            saw_typed,
            saw_computed,
            scaled,
            stepped,
            picked,
            above,
            size,
            count,
            small,
            maybe,
            greeting
        );
    }
}

#[test]
fn the_compiled_greet_times_the_steps_that_the_pipeline_times() {
    let mut pipeline = Pipeline::named(greet::greet_pipeline::GreetPipeline);
    pipeline.observe(true, false);
    let mut live = codeupipe::State::new();
    pipeline.run_with_state(&Payload::new(), &mut live).unwrap();
    let live: Vec<&str> = live.timings().iter().map(|(step, _)| &**step).collect();

    let mut state = greet_compiled::RunState {
        timing: true,
        ..Default::default()
    };
    greet_compiled::run_observed(&Default::default(), &mut state).unwrap();
    let compiled: Vec<&str> = state.timings.iter().map(|(step, _)| *step).collect();
    // The skipped Valve is timed too.
    assert_eq!(compiled, live);
    assert_eq!(compiled, ["TrimNameFilter", "NoteFilter"]);

    // Off, which is the default: no times.
    let mut state = greet_compiled::RunState::default();
    greet_compiled::run_observed(&Default::default(), &mut state).unwrap();
    assert!(state.timings.is_empty());
}

#[test]
fn the_compiled_ledger_gives_the_maps_that_the_pipeline_makes() {
    let pipeline = Pipeline::named(ledger::ledger_pipeline::LedgerPipeline);
    for total in [5.0, 50.0] {
        let mut payload = Payload::new();
        payload.insert("total", total);
        payload.insert("owner", "ada");
        payload.insert("note", "no step names this key");
        let live = pipeline.run(&payload).unwrap();
        let live_seen = pipeline.state().errors()[0].1.to_string();

        let input = ledger_compiled::LedgerData {
            total: Some(total),
            owner: Some("ada".to_string()),
            cup_other: ledger_compiled::Map::from([("note", "no step names this key")]),
            ..Default::default()
        };
        let mut state = ledger_compiled::RunState::default();
        let out = ledger_compiled::run_observed(&input, &mut state).unwrap();
        assert_eq!(ledger_compiled::run(&input).unwrap(), out);

        assert_eq!(
            state.errors[0].1.to_string(),
            sorted(&live_seen, &state.errors[0].1.to_string())
        );
        assert_eq!(out.total, live.get("total").and_then(Value::as_f64));
        assert_eq!(out.owner, text(&live, "owner"));
        assert_eq!(
            format!("{:?}", out.stamp.unwrap()),
            format!("{:?}", live.get("stamp").unwrap())
        );
        assert_eq!(
            format!("{:?}", out.count.unwrap()),
            format!("{:?}", live.get("count").unwrap())
        );
        let draft = out.draft.unwrap();
        let draft = draft.as_map().unwrap();
        let live_draft = live.get("draft").and_then(Value::as_map).unwrap();
        assert_eq!(draft.len(), live_draft.len());
        for (key, value) in draft.iter() {
            assert_eq!(
                format!("{value:?}"),
                format!("{:?}", live_draft.get(key).unwrap()),
                "{key}"
            );
        }
    }
}

/// `live` in the order of `compiled`: the two maps hold the same entries, and only their order can differ.
fn sorted(live: &str, compiled: &str) -> String {
    let parts = |text: &str| -> Vec<String> {
        let mut parts: Vec<String> = text
            .trim_matches(['{', '}'])
            .split(", ")
            .map(String::from)
            .collect();
        parts.sort();
        parts
    };
    if parts(live) == parts(compiled) {
        compiled.to_string()
    } else {
        live.to_string()
    }
}
