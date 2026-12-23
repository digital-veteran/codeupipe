// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
//! codeupipe: the eight primitives.
//!
//! Payload, Filter, Predicate, Valve, Tap, Hook, State and Pipeline, as the
//! contract (conformance/API.md) defines them. A Valve is added with
//! `pipeline.add_valve(predicate, filter)`; its type is not a public name.
//!
//! ```
//! use codeupipe::{Filter, Map, Payload, Pipeline, StepError, Value};
//!
//! struct GreetFilter;
//!
//! impl Filter for GreetFilter {
//!     fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
//!         let name = payload.get("name").and_then(Value::as_str).unwrap_or("World").to_string();
//!         payload.insert("greeting", format!("Hello, {name}!"));
//!         Ok(())
//!     }
//! }
//!
//! let mut pipeline = Pipeline::new();
//! pipeline.add_filter(GreetFilter);
//! let out = pipeline.run(&Payload::from_map(Map::from([("name", "Ada")])))?;
//! assert_eq!(out.get("greeting"), Some(&Value::from("Hello, Ada!")));
//! assert_eq!(pipeline.state().executed(), ["GreetFilter"]);
//! # Ok::<(), StepError>(())
//! ```
//!
//! # What the type system refuses
//!
//! The contract refuses a step without the method of its role when it is
//! added. In Rust that is a compile error.
//!
//! A function is not a step:
//!
//! ```compile_fail
//! use codeupipe::{Payload, Pipeline, StepError};
//! let mut pipeline = Pipeline::new();
//! pipeline.add_filter(|_payload: &mut Payload| -> Result<(), StepError> { Ok(()) });
//! ```
//!
//! The condition of a Valve comes first:
//!
//! ```compile_fail
//! use codeupipe::{Filter, Payload, Pipeline, Predicate, StepError};
//! struct OnPredicate;
//! impl Predicate for OnPredicate {
//!     fn test(&self, _payload: &Payload) -> bool { true }
//! }
//! struct SetFilter;
//! impl Filter for SetFilter {
//!     fn call(&self, _payload: &mut Payload) -> Result<(), StepError> { Ok(()) }
//! }
//! let mut pipeline = Pipeline::new();
//! pipeline.add_valve(SetFilter, OnPredicate);
//! ```
//!
//! A pipeline carries one type. A Filter for a type of your own
//! (`PipelineData`) does not go into a pipeline of `Payload`:
//!
//! ```compile_fail
//! use codeupipe::{Filter, Payload, Pipeline, PipelineData, StepError};
//! #[derive(Clone)]
//! struct Order { price: f64 }
//! impl PipelineData for Order {}
//! struct DiscountFilter;
//! impl Filter<Order> for DiscountFilter {
//!     fn call(&self, order: &mut Order) -> Result<(), StepError> { order.price *= 0.9; Ok(()) }
//! }
//! let mut pipeline: Pipeline<Payload> = Pipeline::new();
//! pipeline.add_filter(DiscountFilter);
//! ```
//!
//! Only a Filter writes. A Tap gets `&Payload`:
//!
//! ```compile_fail
//! use codeupipe::{Payload, StepError, Tap};
//! struct WritingTap;
//! impl Tap for WritingTap {
//!     fn observe(&self, payload: &Payload) -> Result<(), StepError> {
//!         payload.insert("seen", true);
//!         Ok(())
//!     }
//! }
//! ```
//!
//! A misspelled side of a step contract is not a method of the trait:
//!
//! ```compile_fail
//! use codeupipe::{Conditions, Filter, KeyPredicate, Payload, StepError};
//! struct SetFilter;
//! impl Filter for SetFilter {
//!     fn call(&self, _payload: &mut Payload) -> Result<(), StepError> { Ok(()) }
//!     fn require(&self) -> Conditions { vec![Box::new(KeyPredicate::new("n", None))] }
//! }
//! ```
//!
//! A Tap changes nothing, so it has no `ensures`:
//!
//! ```compile_fail
//! use codeupipe::{Conditions, KeyPredicate, Payload, StepError, Tap};
//! struct ReadTap;
//! impl Tap for ReadTap {
//!     fn observe(&self, _payload: &Payload) -> Result<(), StepError> { Ok(()) }
//!     fn ensures(&self) -> Conditions { vec![Box::new(KeyPredicate::new("n", None))] }
//! }
//! ```

mod async_filter;
mod async_hook;
mod async_step_in_sync_run;
mod async_tap;
mod condition_name;
mod conditions;
mod filter;
mod filter_or_async_filter;
mod hook;
mod hook_or_async_hook;
mod hook_work;
mod key_predicate;
mod key_type;
mod map;
mod named_pipeline;
mod payload;
mod pipeline;
mod pipeline_data;
mod predicate;
mod state;
mod step_contract;
mod step_contract_error;
mod step_error;
mod step_kind;
mod step_label;
mod tap;
mod tap_or_async_tap;
mod tap_work;
mod value;
mod valve;
mod work;

pub use async_filter::{AsyncFilter, StepFuture};
pub use async_hook::{AsyncHook, HookFuture};
pub use async_step_in_sync_run::AsyncStepInSyncRun;
pub use async_tap::AsyncTap;
#[doc(hidden)]
pub use condition_name::ConditionName;
pub use conditions::Conditions;
pub use filter::Filter;
pub use filter_or_async_filter::FilterOrAsyncFilter;
pub use hook::Hook;
pub use hook_or_async_hook::HookOrAsyncHook;
pub use key_predicate::KeyPredicate;
pub use key_type::KeyType;
pub use map::Map;
pub use named_pipeline::NamedPipeline;
pub use payload::Payload;
pub use pipeline::Pipeline;
pub use pipeline_data::PipelineData;
pub use predicate::Predicate;
pub use state::{SharedError, State};
pub use step_contract_error::StepContractError;
pub use step_error::StepError;
#[doc(hidden)]
pub use step_kind::{AsyncKind, SyncKind};
pub use tap::Tap;
pub use tap_or_async_tap::TapOrAsyncTap;
pub use value::Value;
