// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <vector>

#include "codeupipe/codeupipe.hpp"

namespace cup_add {

/// A step of a pipeline of a layout, as the file has it: a name, or "valve: [Predicate, Filter]".
struct LayoutStep {
    std::string name;
    std::string predicate;
    std::string filter;
};

/// A call of a pipeline: add_filter, and the class names in it, in order.
struct StepCall {
    std::string method;
    std::vector<std::string> types;

    bool operator==(const StepCall&) const = default;
};

struct Component {
    std::string kind;
    std::string name;
    std::string description;
    /// Only for a pipeline of a layout.
    std::vector<LayoutStep> steps;
    std::vector<std::string> hooks;

    /// NameComponentsFilter: "DiscountFilter", "src/discount_filter.hpp", "tests/discount_filter_test.cpp".
    std::string type_name;
    std::string file_name;
    std::string component_path;
    std::string test_path;
    /// ResolveStepsFilter.
    std::vector<StepCall> calls;
    /// RenderFilesFilter.
    std::string component_text;
    std::string test_text;
};

/// What the pipelines of the command carry from step to step.
struct AddRun {
    /// The directory of the project.
    std::string root;
    /// The arguments after "add".
    std::vector<std::string> args;

    std::string layout_path;
    codeupipe::Value layout;
    /// The directory of the components, relative to the root.
    std::string directory = ".";
    std::vector<Component> components;
    /// The files that the run made, kept, and kept with other steps than those of the layout.
    std::vector<std::string> written;
    std::vector<std::string> kept;
    std::vector<std::string> stale;

    AddRun copy() const { return *this; }
};

}  // namespace cup_add
