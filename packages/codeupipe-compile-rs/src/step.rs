// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use syn::Expr;

use crate::key_test::KeyTest;
use crate::place::Place;

/// The role of a step: what its method is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Filter,
    Predicate,
    Tap,
}

/// One step as the pipeline makes it: its type, and each setting with the
/// literal that the pipeline gives it.
#[derive(Clone)]
pub struct Step {
    pub role: Role,
    pub type_name: String,
    pub settings: Vec<(String, Expr)>,
    /// What it asks, when the step is a `KeyPredicate`.
    pub key_test: Option<KeyTest>,
    /// True when the step is an `AsyncFilter` or an `AsyncTap`: its method is `async`.
    pub asynchronous: bool,
    pub place: Place,
}

/// One `add_...` call of the pipeline.
#[derive(Clone)]
pub enum StepPlan {
    Filter(Step),
    /// The Predicate, then the Filter.
    Valve(Step, Step),
    Tap(Step),
    /// A nested pipeline, which is one step to State and to an Observer: its
    /// label and its own steps.
    Nested(String, Vec<StepPlan>),
}
