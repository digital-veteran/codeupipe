// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <memory>
#include <optional>
#include <string>
#include <vector>

#include "cup_compile/source_file.hpp"
#include "cup_syntax/declarations.hpp"

namespace cup_compile {

/// A step as the pipeline makes it: AtLeastPredicate("qty", 10).
struct StepUse {
    SourcePtr file;
    const cup_syntax::Class* type = nullptr;
    /// The arguments, as code, and the file and the place that they come from.
    std::vector<std::string> arguments;
    SourcePtr made_in;
    std::size_t made_at = 0;
    /// The class of the module that is made for it (LowerStepsFilter).
    std::string lowered;
};

/// codeupipe::KeyPredicate("price", codeupipe::KeyType::number). type is "" for a key that is only there.
struct KeyAsk {
    std::string key;
    std::string type;
};

struct PipelinePlan;

/// A step of a pipeline. A valve has a predicate, or an ask.
struct PlannedStep {
    enum class Kind { filter, valve, tap, pipeline };
    Kind kind = Kind::filter;
    std::string label;
    StepUse step;
    std::optional<StepUse> predicate;
    std::optional<KeyAsk> ask;
    /// The ask, as code (LowerStepsFilter).
    std::string lowered_ask;
    std::shared_ptr<PipelinePlan> nested;
};

struct PipelinePlan {
    std::string name;
    std::vector<PlannedStep> steps;
    std::vector<StepUse> hooks;
};

}  // namespace cup_compile
