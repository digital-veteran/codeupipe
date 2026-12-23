// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use crate::conditions::Conditions;
use crate::payload::Payload;
use crate::pipeline::Pipeline;

/// A pipeline with a name: a type that adds the steps.
///
/// `Pipeline::named(UserOnboarding)` makes the pipeline, and its label is
/// `UserOnboarding`. Rust has no class to extend, so this trait is the named
/// type of the contract (`class UserOnboarding(Pipeline)` in Python).
/// `add_steps` only adds steps.
pub trait NamedPipeline<P = Payload> {
    fn add_steps(&self, pipeline: &mut Pipeline<P>);

    /// What the pipeline needs in its input: its step contract. Asked before
    /// the first step.
    fn requires(&self) -> Conditions<P> {
        Conditions::new()
    }

    /// What the pipeline promises of its result. Asked after the last step.
    fn ensures(&self) -> Conditions<P> {
        Conditions::new()
    }
}
