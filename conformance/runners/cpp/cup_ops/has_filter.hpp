// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Inserts to = has(key).
struct HasFilter : codeupipe::Filter {
    std::string key;
    std::string to;

    HasFilter(std::string key_, std::string to_) : key(std::move(key_)), to(std::move(to_)) {}

    void call(codeupipe::Payload& payload) const override { payload.insert(to, payload.has(key)); }
};

}  // namespace cup_ops
