// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Merges value.
struct MergeFilter : codeupipe::Filter {
    codeupipe::Value::Map value;

    explicit MergeFilter(codeupipe::Value::Map value_) : value(std::move(value_)) {}

    void call(codeupipe::Payload& payload) const override { payload.merge(codeupipe::Payload(value)); }
};

}  // namespace cup_ops
