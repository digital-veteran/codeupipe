// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// True when get(key) is truthy, by the rule of Python: null, false, 0, "" and an empty list or map are
/// false.
struct TruthyPredicate : codeupipe::Predicate {
    std::string key;

    explicit TruthyPredicate(std::string key_) : key(std::move(key_)) {}

    bool test(const codeupipe::Payload& payload) const override {
        const codeupipe::Value& value = payload.get(key);
        if (value.is_null()) return false;
        if (value.is_bool()) return value.as_bool();
        if (value.is_number()) return value.as_number() != 0;
        if (value.is_string()) return !value.as_string().empty();
        if (value.is_list()) return !value.as_list().empty();
        return !value.as_map().empty();
    }
};

}  // namespace cup_ops
