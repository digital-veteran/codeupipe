// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use crate::step::Step;

/// The step contract of a step or of a pipeline, as its source writes it.
#[derive(Clone, Default)]
pub struct Contract {
    pub requires: Vec<Condition>,
    pub ensures: Vec<Condition>,
}

/// One condition, with the name that the error of the live run gives it.
#[derive(Clone)]
pub struct Condition {
    pub name: String,
    pub predicate: Step,
}

/// What a `KeyPredicate` asks: is the key there, with this type
/// (`KeyType::Number` is `Number`)?
#[derive(Clone)]
pub struct KeyTest {
    pub key: String,
    pub key_type: Option<String>,
}

impl Contract {
    pub fn is_empty(&self) -> bool {
        self.requires.is_empty() && self.ensures.is_empty()
    }

    /// Each side with its conditions, in the order in which they are lowered.
    pub fn sides(&self) -> [(&'static str, &[Condition]); 2] {
        [("requires", &self.requires), ("ensures", &self.ensures)]
    }
}
