// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use crate::predicate::Predicate;
use crate::work::Work;

/// Valve: joins a Predicate to a Filter. The Filter runs only when the
/// Predicate is true.
///
/// `Pipeline::add_valve(predicate, filter)` makes one. It is not a public name.
pub(crate) struct Valve<P> {
    pub(crate) predicate: Box<dyn Predicate<P>>,
    pub(crate) filter: Work<P>,
}
