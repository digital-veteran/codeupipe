// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <functional>
#include <vector>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Where the steps of a case record what they see, and the function that runs its pipeline again.
struct Sink {
    codeupipe::Value::List taps;
    std::function<void(const codeupipe::Value::Map& input)> run_again;
    std::vector<codeupipe::State> inner_states;
};

}  // namespace cup_ops
