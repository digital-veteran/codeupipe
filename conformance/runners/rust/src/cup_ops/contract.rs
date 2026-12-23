// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Conditions, KeyPredicate, Predicate, Value};

use super::{EqualsPredicate, TruthyPredicate};

/// One condition of a case.
#[derive(Clone)]
pub enum Condition {
    Key(KeyPredicate),
    Equals { key: String, value: Value },
    Truthy { key: String },
}

/// The step contract of a case: the runtime asks a step for its conditions,
/// and this makes them.
#[derive(Clone, Default)]
pub struct Contract {
    pub requires: Vec<Condition>,
    pub ensures: Vec<Condition>,
}

// cup: allow-plain an edge of the runner: it makes the conditions of a case
impl Contract {
    pub fn is_empty(&self) -> bool {
        self.requires.is_empty() && self.ensures.is_empty()
    }

    pub fn conditions(side: &[Condition]) -> Conditions {
        side.iter()
            .map(|condition| -> Box<dyn Predicate> {
                match condition.clone() {
                    Condition::Key(predicate) => Box::new(predicate),
                    Condition::Equals { key, value } => Box::new(EqualsPredicate { key, value }),
                    Condition::Truthy { key } => Box::new(TruthyPredicate { key }),
                }
            })
            .collect()
    }
}
