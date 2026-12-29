// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Inserts key = value into a copy, and to = the copy as a map into the payload.
struct ForkFilter : codeupipe::Filter {
    std::string key;
    codeupipe::Value value;
    std::string to;

    ForkFilter(std::string key_, codeupipe::Value value_, std::string to_)
        : key(std::move(key_)), value(std::move(value_)), to(std::move(to_)) {}

    void call(codeupipe::Payload& payload) const override {
        codeupipe::Payload copied = payload.copy();
        copied.insert(key, value);
        payload.insert(to, copied.to_dict());
    }
};

}  // namespace cup_ops
