// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Inserts key = value in a statement of its own.
struct MutateFilter : codeupipe::Filter {
    std::string key;
    codeupipe::Value value;

    MutateFilter(std::string key_, codeupipe::Value value_)
        : key(std::move(key_)), value(std::move(value_)) {}

    void call(codeupipe::Payload& payload) const override { payload.insert(key, value); }
};

}  // namespace cup_ops
