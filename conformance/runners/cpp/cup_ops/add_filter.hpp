// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Inserts key = get(key, 0) + by.
struct AddFilter : codeupipe::Filter {
    std::string key;
    double by;

    AddFilter(std::string key_, double by_) : key(std::move(key_)), by(by_) {}

    void call(codeupipe::Payload& payload) const override {
        payload.insert(key, payload.get(key, 0).as_number() + by);
    }
};

}  // namespace cup_ops
