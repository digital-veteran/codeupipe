// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <functional>

#include "cup_compile/plan.hpp"

namespace cup_compile {

/// Each step and predicate of a plan, in the order of the run, with those of its nested pipelines, then its
/// hooks.
// cup: allow-plain shared by the Filters: a walk of the plan
inline void each_step(PipelinePlan& plan, const std::function<void(StepUse&)>& visit) {
    for (PlannedStep& step : plan.steps) {
        if (step.predicate) visit(*step.predicate);
        if (step.nested) {
            each_step(*step.nested, visit);
        } else {
            visit(step.step);
        }
    }
    for (StepUse& hook : plan.hooks) visit(hook);
}

/// Each question of a KeyPredicate, with those of the nested pipelines.
// cup: allow-plain shared by the Filters: a walk of the plan
inline void each_ask(const PipelinePlan& plan, const std::function<void(const KeyAsk&)>& visit) {
    for (const PlannedStep& step : plan.steps) {
        if (step.ask) visit(*step.ask);
        if (step.nested) each_ask(*step.nested, visit);
    }
}

}  // namespace cup_compile
