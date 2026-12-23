// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use crate::payload::Payload;
use crate::predicate::Predicate;

/// The conditions of one side of a step contract: what `requires` and
/// `ensures` give. They are Predicates, asked in order.
///
/// ```
/// use codeupipe::{Conditions, KeyPredicate, KeyType};
///
/// fn requires() -> Conditions {
///     vec![Box::new(KeyPredicate::new("price", KeyType::Number))]
/// }
/// # assert_eq!(requires().len(), 1);
/// ```
pub type Conditions<P = Payload> = Vec<Box<dyn Predicate<P>>>;
