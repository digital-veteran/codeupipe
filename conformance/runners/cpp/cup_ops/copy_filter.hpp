// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Inserts to = get(from), which is null when from is absent.
struct CopyFilter : codeupipe::Filter {
    std::string from;
    std::string to;

    CopyFilter(std::string from_, std::string to_) : from(std::move(from_)), to(std::move(to_)) {}

    void call(codeupipe::Payload& payload) const override {
        codeupipe::Value value = payload.get(from);
        payload.insert(to, std::move(value));
    }
};

}  // namespace cup_ops
