// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Inserts to = to_dict().
struct ToDictFilter : codeupipe::Filter {
    std::string to;

    explicit ToDictFilter(std::string to_) : to(std::move(to_)) {}

    void call(codeupipe::Payload& payload) const override { payload.insert(to, payload.to_dict()); }
};

}  // namespace cup_ops
