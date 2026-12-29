// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <memory>
#include <set>
#include <string>
#include <vector>

#include "cup_compile/keys.hpp"
#include "cup_compile/plan.hpp"
#include "cup_compile/source_file.hpp"

namespace cup_compile {

/// What the pipeline of the compiler carries from step to step.
struct CompileRun {
    /// The files, or directories, of the pipeline and its steps.
    std::vector<std::string> paths;
    /// The class of the pipeline.
    std::string pipeline;
    /// The namespace of the module.
    std::string name_space;

    /// ReadSourcesFilter.
    std::vector<SourcePtr> sources;
    /// ResolvePipelineFilter.
    PipelinePlan plan;
    /// TypeKeysFilter.
    Keys keys;
    /// LowerStepsFilter: the text of each class of a step, and of each constant, function and type that they
    /// use.
    std::vector<std::string> classes;
    std::vector<std::string> helpers;
    std::set<std::string> includes;
    /// What the module needs besides the steps.
    bool uses_value = false;
    bool uses_map = false;
    bool uses_copy_merge = false;
    /// EmitModuleFilter.
    std::string module;

    CompileRun copy() const { return *this; }
};

}  // namespace cup_compile
