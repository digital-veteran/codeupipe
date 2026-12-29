// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <iostream>
#include <string_view>

#include "codeupipe/codeupipe.hpp"

/// A Hook: it sees the lifecycle. step is the label of the step, and "" for the pipeline itself.
struct PrintStepsHook : codeupipe::Hook {
    void before(std::string_view step, const codeupipe::Payload&) const override {
        if (!step.empty()) std::cout << "  " << step << "\n";
    }
};
