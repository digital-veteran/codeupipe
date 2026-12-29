// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Removes key.
struct RemoveFilter : codeupipe::Filter {
    std::string key;

    explicit RemoveFilter(std::string key_) : key(std::move(key_)) {}

    void call(codeupipe::Payload& payload) const override { payload.remove(key); }
};

}  // namespace cup_ops
