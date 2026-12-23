// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
//! Rust conformance runner: runs the cases and reports what happened.
//!
//!     runner <target> < cases.json > results.json
//!
//! Targets
//!     run         the Pipeline of packages/codeupipe-rs
//!     run_async   its run_async, with async and sync steps in turn
//!     bench:run   the same, timed on the scenarios of conformance/bench
//!
//! The runner never judges; conformance/run.py compares the results of every
//! target with the same expectations.
mod bench;
mod cup_ops;
mod json;
mod target;

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use codeupipe::{Filter, KeyPredicate, KeyType, Map, Payload, Pipeline, Predicate, State, Value};
use cup_ops::{
    sink, AddFilter, AppendFilter, Condition, Contract, ContractedFilter, ContractedTap,
    CopyFilter, EqualsPredicate, FailFilter, FailTap, ForkFilter, HasFilter, MergeFilter,
    MutateFilter, NoopHook, NoopTap, RecordHook, RecordTap, RemoveFilter, RunAgainFilter,
    SetFilter, ToDictFilter, TruthyPredicate,
};
use target::{Mixed, Target};

/// A case that this runner cannot express. It is reported, never judged.
struct Unsupported(String);

fn field<'a>(spec: &'a Map, name: &str) -> Result<&'a Value, Unsupported> {
    spec.get(name)
        .ok_or_else(|| Unsupported(format!("the step has no '{name}'")))
}

fn text(spec: &Map, name: &str) -> Result<String, Unsupported> {
    field(spec, name)?
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| Unsupported(format!("'{name}' is not a string")))
}

fn number(spec: &Map, name: &str) -> Result<f64, Unsupported> {
    field(spec, name)?
        .as_f64()
        .ok_or_else(|| Unsupported(format!("'{name}' is not a number")))
}

fn map<'a>(spec: &'a Map, name: &str) -> Result<&'a Map, Unsupported> {
    field(spec, name)?
        .as_map()
        .ok_or_else(|| Unsupported(format!("'{name}' is not an object")))
}

fn value(spec: &Map, name: &str) -> Result<Value, Unsupported> {
    field(spec, name).cloned()
}

/// Where a Filter goes: alone, or behind a Predicate. `add_filter` and
/// `add_valve` take the type of the step, which gives its label, so the
/// Filter is handed over by its own type and not as a `Box<dyn Filter>`.
trait UseFilter {
    fn add<F: Filter + Send + Sync + 'static>(self, filter: F);
}

struct AsFilter<'a, T>(&'a mut T);

impl<T: Target> UseFilter for AsFilter<'_, T> {
    fn add<F: Filter + Send + Sync + 'static>(self, filter: F) {
        self.0.filter(filter);
    }
}

struct AsWaiting<'a, T>(&'a mut T);

impl<T: Target> UseFilter for AsWaiting<'_, T> {
    fn add<F: Filter + Send + Sync + 'static>(self, filter: F) {
        self.0.waiting_filter(filter);
    }
}

struct AsValve<'a, T, P>(&'a mut T, P);

impl<T: Target, P: Predicate + Send + Sync + 'static> UseFilter for AsValve<'_, T, P> {
    fn add<F: Filter + Send + Sync + 'static>(self, filter: F) {
        self.0.valve(self.1, filter);
    }
}

/// The Filter gets the step contract of the case, and then goes where `U` puts it.
struct WithContract<U>(U, Contract);

// cup: allow-plain the entry of the runner: it gives a step the contract of its case
impl<U: UseFilter> UseFilter for WithContract<U> {
    fn add<F: Filter + Send + Sync + 'static>(self, filter: F) {
        let WithContract(to, contract) = self;
        if contract.is_empty() {
            to.add(filter);
        } else {
            to.add(ContractedFilter { filter, contract });
        }
    }
}

// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn condition(spec: &Map) -> Result<Condition, Unsupported> {
    let key_type = match spec.get("type").and_then(Value::as_str) {
        None => None,
        Some("null") => Some(KeyType::Null),
        Some("bool") => Some(KeyType::Bool),
        Some("number") => Some(KeyType::Number),
        Some("string") => Some(KeyType::String),
        Some("list") => Some(KeyType::List),
        Some("map") => Some(KeyType::Map),
        Some(name) => return Err(Unsupported(format!("unknown type '{name}'"))),
    };
    Ok(match text(spec, "op")?.as_str() {
        "key" => Condition::Key(KeyPredicate::new(text(spec, "key")?, key_type)),
        "equals" => Condition::Equals {
            key: text(spec, "key")?,
            value: value(spec, "value")?,
        },
        "truthy" => Condition::Truthy {
            key: text(spec, "key")?,
        },
        "fail" => {
            return Err(Unsupported(
                "a Predicate in Rust gives a bool, and cannot fail".to_string(),
            ))
        }
        op => return Err(Unsupported(format!("unknown condition op '{op}'"))),
    })
}

/// The `requires` and `ensures` of a step or of the case.
// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn contract_of(spec: &Map) -> Result<Contract, Unsupported> {
    let side = |name: &str| -> Result<Vec<Condition>, Unsupported> {
        let given = spec.get(name).and_then(Value::as_list).unwrap_or(&[]);
        given
            .iter()
            .map(|one| match one.as_map() {
                Some(one) => condition(one),
                None => Err(Unsupported("a condition is not an object".to_string())),
            })
            .collect()
    };
    Ok(Contract {
        requires: side("requires")?,
        ensures: side("ensures")?,
    })
}

// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn add_filter(spec: &Map, to: impl UseFilter) -> Result<(), Unsupported> {
    let to = WithContract(to, contract_of(spec)?);
    match text(spec, "op")?.as_str() {
        "set" => to.add(SetFilter {
            key: text(spec, "key")?,
            value: value(spec, "value")?,
        }),
        "copy" => to.add(CopyFilter {
            from: text(spec, "from")?,
            to: text(spec, "to")?,
        }),
        "add" => to.add(AddFilter {
            key: text(spec, "key")?,
            by: number(spec, "by")?,
        }),
        "append" => to.add(AppendFilter {
            key: text(spec, "key")?,
            value: value(spec, "value")?,
        }),
        "remove" => to.add(RemoveFilter {
            key: text(spec, "key")?,
        }),
        "merge" => to.add(MergeFilter {
            value: map(spec, "value")?.clone(),
        }),
        "has" => to.add(HasFilter {
            key: text(spec, "key")?,
            to: text(spec, "to")?,
        }),
        "mutate" => to.add(MutateFilter {
            key: text(spec, "key")?,
            value: value(spec, "value")?,
        }),
        "fail" => to.add(FailFilter {
            message: text(spec, "message")?,
        }),
        "run_again" => to.add(RunAgainFilter {
            input: map(spec, "input")?.clone(),
        }),
        "to_dict" => to.add(ToDictFilter {
            to: text(spec, "to")?,
        }),
        "fork" => to.add(ForkFilter {
            key: text(spec, "key")?,
            value: value(spec, "value")?,
            to: text(spec, "to")?,
        }),
        op => return Err(Unsupported(format!("unknown filter op '{op}'"))),
    }
    Ok(())
}

// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn add_tap(spec: &Map, pipeline: &mut impl Target) -> Result<(), Unsupported> {
    let contract = contract_of(spec)?;
    if !contract.is_empty() {
        if text(spec, "op")? != "record" {
            return Err(Unsupported(
                "only a record Tap has a step contract here".to_string(),
            ));
        }
        let tap = RecordTap {
            key: text(spec, "key")?,
        };
        pipeline.tap(ContractedTap { tap, contract });
        return Ok(());
    }
    match text(spec, "op")?.as_str() {
        "record" => pipeline.tap(RecordTap {
            key: text(spec, "key")?,
        }),
        "fail" => pipeline.tap(FailTap {
            message: text(spec, "message")?,
        }),
        "noop" => pipeline.tap(NoopTap),
        op => return Err(Unsupported(format!("unknown tap op '{op}'"))),
    }
    Ok(())
}

// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn add_valve(when: &Map, filter: &Map, pipeline: &mut impl Target) -> Result<(), Unsupported> {
    match text(when, "op")?.as_str() {
        "equals" => {
            let predicate = EqualsPredicate {
                key: text(when, "key")?,
                value: value(when, "value")?,
            };
            add_filter(filter, AsValve(pipeline, predicate))
        }
        "truthy" => {
            let predicate = TruthyPredicate {
                key: text(when, "key")?,
            };
            add_filter(filter, AsValve(pipeline, predicate))
        }
        op => Err(Unsupported(format!("unknown valve op '{op}'"))),
    }
}

fn steps_of(spec: &Map) -> Result<&[Value], Unsupported> {
    field(spec, "steps")?
        .as_list()
        .ok_or_else(|| Unsupported("'steps' is not a list".to_string()))
}

// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn build<T: Target>(steps: &[Value], pipeline: &mut T) -> Result<(), Unsupported> {
    for step in steps {
        let step = step
            .as_map()
            .ok_or_else(|| Unsupported("a step is not an object".to_string()))?;
        match text(step, "kind")?.as_str() {
            "filter" if step.get("async") == Some(&Value::Bool(true)) => {
                add_filter(step, AsWaiting(pipeline))?
            }
            "filter" => add_filter(step, AsFilter(pipeline))?,
            "tap" => add_tap(step, pipeline)?,
            "valve" => add_valve(map(step, "when")?, map(step, "filter")?, pipeline)?,
            "pipeline" => {
                let mut inner = T::with_contract(contract_of(step)?);
                build(steps_of(step)?, &mut inner)?;
                pipeline.pipeline(inner);
            }
            kind => return Err(Unsupported(format!("unknown step kind '{kind}'"))),
        }
    }
    Ok(())
}

/// Label to the step name of the case. The cases name their steps, and the
/// runtime reports labels (conformance/API.md). The steps are added in the
/// order of the case, so the two lists are side by side. A label that the
/// runtime reports and that is not in this map stays as it is, and fails the
/// comparison.
fn names_by_label(pipeline: &impl Target, steps: &[Value]) -> HashMap<String, String> {
    pipeline
        .step_labels()
        .into_iter()
        .zip(steps)
        .map(|(label, step)| {
            let name = step.as_map().and_then(|step| step.get("name"));
            (
                label,
                name.and_then(Value::as_str).unwrap_or("").to_string(),
            )
        })
        .collect()
}

fn names(labels: &[String], named: &impl Fn(&str) -> String) -> Value {
    Value::List(
        labels
            .iter()
            .map(|label| Value::from(named(label)))
            .collect(),
    )
}

// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn run_case<T: Target>(spec: &Map) -> Result<Value, Unsupported> {
    let steps = steps_of(spec)?;
    let mut pipeline = T::with_contract(contract_of(spec)?);
    build(steps, &mut pipeline)?;
    let by_label = names_by_label(&pipeline, steps);
    let named = |label: &str| {
        by_label
            .get(label)
            .cloned()
            .unwrap_or_else(|| label.to_string())
    };
    let waits = spec.get("hooks") == Some(&Value::from("async"));
    let hooks = waits || spec.get("hooks") == Some(&Value::Bool(true));
    let events = Arc::new(Mutex::new(Vec::new()));
    if hooks {
        let hook = RecordHook {
            events: Arc::clone(&events),
        };
        if waits {
            pipeline.waiting_hook(hook);
        } else {
            pipeline.hook(hook);
        }
    }

    // A run_again step runs this pipeline again, as the TypeScript runner does.
    let pipeline = Arc::new(pipeline);
    let again = Arc::downgrade(&pipeline);
    sink::set_run_again(Some(Rc::new(move |input: Map| {
        let pipeline = again.upgrade().ok_or("the pipeline is gone")?;
        let mut state = State::new();
        let result = pipeline.run_into(&Payload::from_map(input), &mut state);
        sink::keep_inner_state(state);
        result.map(|_| ())
    })));

    let input = Payload::from_map(map(spec, "input")?.clone());
    let mut result = Map::new();
    result.insert("id", value(spec, "id")?);
    // With "given_state", the caller gives the State of the run. If not, the run makes one.
    let mut given = (spec.get("given_state") == Some(&Value::Bool(true))).then(State::new);
    let ran = match given.as_mut() {
        Some(state) => pipeline.run_into(&input, state),
        None => pipeline.run_once(&input),
    };
    match ran {
        Ok(output) => result.insert("output", output.to_dict()),
        Err(error) => result.insert("error", error.to_string()),
    };
    sink::set_run_again(None);
    let report = |state: &State| {
        let errors: Vec<String> = state
            .errors()
            .iter()
            .map(|(label, _)| label.clone())
            .collect();
        Value::Map(Map::from([
            ("executed", names(state.executed(), &named)),
            ("skipped", names(state.skipped(), &named)),
            ("errors", names(&errors, &named)),
        ]))
    };
    let last = pipeline.last_state();
    result.insert("state", report(given.as_ref().unwrap_or(&last)));
    result.insert("pipeline_state", report(&last));
    let inner: Vec<Value> = sink::take_inner_states().iter().map(report).collect();
    result.insert("inner_states", Value::List(inner));
    result.insert("taps", sink::take());
    if hooks {
        let events: Vec<Value> = events
            .lock()
            .expect("no step panics while it holds the events")
            .iter()
            .map(|event| {
                let (kind, label) = event.split_once(':').unwrap_or((event, ""));
                let step = if label.is_empty() {
                    String::new()
                } else {
                    named(label)
                };
                Value::from(format!("{kind}:{step}"))
            })
            .collect();
        result.insert("hooks", Value::List(events));
    }
    result.insert("input_after", input.to_dict());
    Ok(Value::Map(result))
}

// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn bench_case(spec: &Map) -> Result<Value, Unsupported> {
    let mut pipeline = Pipeline::new();
    build(steps_of(spec)?, &mut pipeline)?;
    if spec.get("hooks") == Some(&Value::from("noop")) {
        pipeline.use_hook(NoopHook);
    }
    let input = Payload::from_map(map(spec, "input")?.clone());
    Ok(bench::bench(value(spec, "id")?, pipeline, input))
}

// cup: allow-plain the entry of the runner: it builds each case's pipeline from the JSON vocabulary and reports the result
fn main() -> ExitCode {
    let target = std::env::args().nth(1).unwrap_or_default();
    let run: fn(&Map) -> Result<Value, Unsupported> = match target.as_str() {
        "run" => run_case::<Pipeline>,
        "run_async" => run_case::<Mixed>,
        "bench:run" => bench_case,
        _ => {
            eprintln!("unknown target '{target}'. The targets are: run, run_async, bench:run");
            return ExitCode::from(2);
        }
    };
    let mut text = String::new();
    if let Err(error) = io::stdin().read_to_string(&mut text) {
        eprintln!("cannot read the cases: {error}");
        return ExitCode::from(2);
    }
    let cases = match json::read(&text) {
        Ok(Value::List(cases)) => cases,
        Ok(_) => {
            eprintln!("the cases are not a list");
            return ExitCode::from(2);
        }
        Err(error) => {
            eprintln!("cannot read the cases: {error}");
            return ExitCode::from(2);
        }
    };

    let mut results = Vec::new();
    for case in &cases {
        sink::take();
        let Some(spec) = case.as_map() else {
            eprintln!("a case is not an object");
            return ExitCode::from(2);
        };
        results.push(match run(spec) {
            Ok(result) => result,
            Err(Unsupported(reason)) => Value::Map(Map::from([
                ("id", spec.get("id").cloned().unwrap_or(Value::Null)),
                ("unsupported", Value::from(reason)),
            ])),
        });
    }
    let mut out = io::stdout().lock();
    if writeln!(out, "{}", json::write(&Value::List(results))).is_err() {
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}
