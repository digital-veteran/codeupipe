// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use std::collections::HashMap;

use crate::condition_name::ConditionName;
use crate::conditions::Conditions;
use crate::predicate::Predicate;
use crate::step_contract_error::StepContractError;
use crate::step_error::StepError;

/// One side of a step contract: each condition, with its name.
struct Side<P>(Vec<(String, Box<dyn Predicate<P>>)>);

struct Sides<P> {
    requires: Side<P>,
    ensures: Side<P>,
}

/// The two sides of one step contract, read once. The first false condition
/// stops the check. A step with no condition has `None`, so that a run asks
/// only that.
pub(crate) struct StepContract<P>(Option<Box<Sides<P>>>);

// cup: allow-plain the framework itself: a primitive is made of this
impl<P> Side<P> {
    fn new(conditions: Conditions<P>) -> Self {
        let mut uses: HashMap<String, usize> = HashMap::new();
        let named = conditions.into_iter().map(|condition| {
            let name = match condition.condition_name() {
                ConditionName::Whole(name) => name,
                ConditionName::Type(base) => {
                    let count = uses.entry(base.clone()).or_insert(0);
                    *count += 1;
                    match *count {
                        1 => base,
                        n => format!("{base}#{n}"),
                    }
                }
            };
            (name, condition)
        });
        Side(named.collect())
    }

    fn check(&self, side: &'static str, step: &str, payload: &P) -> Result<(), StepError> {
        for (name, condition) in &self.0 {
            if !condition.test(payload) {
                return Err(Box::new(StepContractError {
                    step: step.to_string(),
                    side,
                    condition: name.clone(),
                }));
            }
        }
        Ok(())
    }
}

// cup: allow-plain the framework itself: a primitive is made of this
impl<P> StepContract<P> {
    pub(crate) fn new(requires: Conditions<P>, ensures: Conditions<P>) -> Self {
        if requires.is_empty() && ensures.is_empty() {
            return StepContract(None);
        }
        StepContract(Some(Box::new(Sides {
            requires: Side::new(requires),
            ensures: Side::new(ensures),
        })))
    }

    /// Asked before `step` runs.
    #[inline]
    pub(crate) fn requires(&self, step: &str, payload: &P) -> Result<(), StepError> {
        match &self.0 {
            None => Ok(()),
            Some(sides) => sides.requires.check("requires", step, payload),
        }
    }

    /// Asked after `step` ran.
    #[inline]
    pub(crate) fn ensures(&self, step: &str, payload: &P) -> Result<(), StepError> {
        match &self.0 {
            None => Ok(()),
            Some(sides) => sides.ensures.check("ensures", step, payload),
        }
    }
}
