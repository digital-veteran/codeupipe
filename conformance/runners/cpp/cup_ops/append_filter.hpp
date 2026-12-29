// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Inserts key = a copy of the list at key, or of an empty one, with value added.
struct AppendFilter : codeupipe::Filter {
    std::string key;
    codeupipe::Value value;

    AppendFilter(std::string key_, codeupipe::Value value_)
        : key(std::move(key_)), value(std::move(value_)) {}

    void call(codeupipe::Payload& payload) const override {
        codeupipe::Value::List list;
        if (!payload.get(key).is_null()) list = payload.get(key).as_list();
        list.push_back(value);
        payload.insert(key, std::move(list));
    }
};

}  // namespace cup_ops
