// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// True when get(key) == value, by content.
struct EqualsPredicate : codeupipe::Predicate {
    std::string key;
    codeupipe::Value value;

    EqualsPredicate(std::string key_, codeupipe::Value value_)
        : key(std::move(key_)), value(std::move(value_)) {}

    bool test(const codeupipe::Payload& payload) const override { return payload.get(key) == value; }
};

}  // namespace cup_ops
