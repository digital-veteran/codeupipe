// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
//! Compiled code checks step contracts as the live run does: the same output,
//! the same error, and the same State and Hook calls.
use std::sync::{Arc, Mutex};

use codeupipe::{Hook, Map, Payload, Pipeline, State, StepContractError, StepError, Value};

#[path = "fixtures/checked/mod.rs"]
mod checked;
#[path = "expected/checked.rs"]
mod checked_compiled;
#[path = "expected/scale.rs"]
mod scale_compiled;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<String>>>);

impl Log {
    fn note(&self, what: &str, step: Option<&str>) {
        let mut log = self.0.lock().unwrap();
        log.push(format!("{what} {}", step.unwrap_or("-")));
    }
    fn taken(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

impl Hook for Log {
    fn before(&self, step: Option<&str>, _: &Payload) {
        self.note("before", step);
    }
    fn after(&self, step: Option<&str>, _: &Payload) {
        self.note("after", step);
    }
    fn on_error(&self, step: Option<&str>, error: &StepError, _: &Payload) {
        self.note(&format!("{error}:"), step);
    }
}

impl<D> checked_compiled::Observer<D> for Log {
    fn before(&mut self, step: Option<&'static str>, _: &D) {
        self.note("before", step);
    }
    fn after(&mut self, step: Option<&'static str>, _: &D) {
        self.note("after", step);
    }
    fn on_error(&mut self, step: Option<&'static str>, error: &StepError, _: &D) {
        self.note(&format!("{error}:"), step);
    }
}

fn live_state(state: &State) -> String {
    let errors: Vec<String> = state
        .errors()
        .iter()
        .map(|(step, error)| format!("{step}: {error}"))
        .collect();
    format!("{:?} {:?} {errors:?}", state.executed(), state.skipped())
}

/// The values that a caller gives for one key, and its absence.
type Choices = Vec<Option<Value>>;

fn choices<const N: usize>(values: [Value; N]) -> Choices {
    std::iter::once(None)
        .chain(values.into_iter().map(Some))
        .collect()
}

#[test]
fn each_input_gives_what_the_live_run_gives() {
    let mut pipeline = Pipeline::named(checked::checked_pipeline::CheckedPipeline);
    let log = Log::default();
    pipeline.use_hook(log.clone());
    let mut errors: Vec<String> = Vec::new();
    let list = || Value::List(Vec::new());
    let map = || Value::Map(Map::new());
    let numbers = [-1, 0, 5, 40, 200, 1500, 9000].map(Value::from);
    for price in choices(numbers) {
        for qty in choices([Value::from(1), Value::from(90)]) {
            for name in choices([Value::from("Ada")]) {
                for items in choices([list(), Value::Null, Value::from(1)]) {
                    for extra in choices([map(), list(), Value::Null]) {
                        let mut input = Payload::new();
                        let given = [
                            ("price", &price),
                            ("qty", &qty),
                            ("name", &name),
                            ("items", &items),
                            ("extra", &extra),
                        ];
                        for (key, value) in given {
                            if let Some(value) = value {
                                input.insert(key, value.clone());
                            }
                        }
                        let live = pipeline.run(&input).map_err(|error| error.to_string());
                        let live_log = log.taken();

                        let any = |value: &Option<Value>| {
                            value.as_ref().map(|value| match value {
                                Value::Null => checked_compiled::Value::Null,
                                Value::Number(n) => checked_compiled::Value::Number(*n),
                                Value::List(_) => checked_compiled::Value::List(Vec::new()),
                                Value::Map(_) => {
                                    checked_compiled::Value::Map(checked_compiled::Map::new())
                                }
                                other => panic!("no such choice: {other:?}"),
                            })
                        };
                        let data = checked_compiled::CheckedData {
                            price: price.as_ref().and_then(Value::as_f64),
                            qty: qty.as_ref().and_then(Value::as_f64),
                            name: name.as_ref().and_then(Value::as_str).map(String::from),
                            items: any(&items),
                            extra: any(&extra),
                            ..Default::default()
                        };
                        let mut seen = (checked_compiled::RunState::default(), log.clone());
                        let made = checked_compiled::run_observed(&data, &mut seen)
                            .map_err(|error| error.to_string());
                        let about = format!("{input:?}");
                        assert_eq!(log.taken(), live_log, "{about}");
                        let state = seen.0;
                        let tap_errors: Vec<String> = state
                            .errors
                            .iter()
                            .map(|(step, error)| format!("{step}: {error}"))
                            .collect();
                        assert_eq!(
                            format!("{:?} {:?} {tap_errors:?}", state.executed, state.skipped),
                            live_state(&pipeline.state()),
                            "{about}"
                        );
                        let plain = checked_compiled::run(&data).map_err(|error| error.to_string());
                        assert_eq!(plain, made, "{about}");
                        match (live, made) {
                            (Err(live), Err(made)) => {
                                assert_eq!(made, live, "{about}");
                                if !errors.contains(&live) {
                                    errors.push(live);
                                }
                            }
                            (Ok(live), Ok(made)) => {
                                let number = |key| live.get(key).and_then(Value::as_f64);
                                let text = |key| live.get(key).and_then(Value::as_str);
                                assert_eq!(made.price, number("price"), "{about}");
                                assert_eq!(made.qty, number("qty"), "{about}");
                                assert_eq!(made.label.as_deref(), text("label"), "{about}");
                                assert_eq!(made.paid, Some(true), "{about}");
                                assert_eq!((made.items, made.extra), (data.items, data.extra));
                            }
                            (live, made) => panic!("{about}: live {live:?}, compiled {made:?}"),
                        }
                    }
                }
            }
        }
    }
    errors.sort();
    // The inputs reach each check that can fail.
    assert_eq!(
        errors,
        [
            "CheckedPipeline ensures LimitPredicate",
            "CheckedPipeline requires KeyPredicate(extra, map)",
            "CheckedPipeline requires LimitPredicate",
            "LabelPipeline ensures KeyPredicate(label, string)",
            "LabelPipeline requires KeyPredicate(items)",
            "PayFilter ensures KeyPredicate(paid, bool)",
            "ScaleFilter requires LimitPredicate",
            "ScaleFilter#2 ensures LimitPredicate#2",
            "ScaleFilter#3 requires KeyPredicate(qty, number)",
            "a price below 0",
        ]
    );
}

#[test]
fn the_error_has_the_fields_of_the_live_one() {
    let input = scale_compiled::ScaleData::default();
    let made = scale_compiled::run(&input).unwrap_err();
    let made = made
        .downcast_ref::<scale_compiled::StepContractError>()
        .expect("the error of the module");
    let live = Pipeline::named(checked::scale_pipeline::ScalePipeline)
        .run(&Payload::new())
        .unwrap_err();
    let live = live.downcast_ref::<StepContractError>().unwrap();
    assert_eq!(
        (made.step, made.side, made.condition),
        (live.step.as_str(), live.side, live.condition.as_str())
    );
    assert_eq!(made.to_string(), live.to_string());
}
