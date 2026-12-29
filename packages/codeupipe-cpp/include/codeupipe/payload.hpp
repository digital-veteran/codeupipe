// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <initializer_list>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "codeupipe/value.hpp"

namespace codeupipe {

/// Payload carries the data of a run: keys, which are strings, and values.
///
/// A write (insert, remove, merge, with_trace) changes the payload and gives it back, so writes chain. copy()
/// gives a payload of its own.
class Payload {
 public:
    Payload() = default;
    /// The map that the caller gives is copied.
    Payload(Value::Map data) : data_(std::move(data)) {}
    Payload(std::initializer_list<Value::Map::value_type> data) : data_(data) {}

    /// The value, or a null Value when the key is absent. has() tells the two apart.
    const Value& get(std::string_view key) const {
        static const Value absent;
        const auto found = data_.find(key);
        return found == data_.end() ? absent : found->second;
    }
    /// The value, or fallback when the key is absent.
    Value get(std::string_view key, Value fallback) const {
        const auto found = data_.find(key);
        return found == data_.end() ? std::move(fallback) : found->second;
    }
    /// The key is there, also with a null value.
    bool has(std::string_view key) const { return data_.find(key) != data_.end(); }

    Payload& insert(std::string_view key, Value value) {
        if (const auto found = data_.find(key); found != data_.end()) {
            found->second = std::move(value);
        } else {
            data_.emplace(std::string(key), std::move(value));
        }
        return *this;
    }
    Payload& remove(std::string_view key) {
        if (const auto found = data_.find(key); found != data_.end()) data_.erase(found);
        return *this;
    }
    /// Writes each key of other into this payload.
    Payload& merge(const Payload& other) {
        for (const auto& [key, value] : other.data_) data_.insert_or_assign(key, value);
        return *this;
    }

    Payload copy() const { return *this; }
    Value::Map to_dict() const { return data_; }

    Payload& with_trace(std::string id) {
        trace_id_ = std::move(id);
        return *this;
    }
    /// "" until it is set.
    const std::string& trace_id() const { return trace_id_; }
    const std::vector<std::string>& lineage() const { return lineage_; }
    /// Used by the Pipeline, when lineage is on.
    void stamp(std::string_view label) { lineage_.emplace_back(label); }

 private:
    Value::Map data_;
    std::string trace_id_;
    std::vector<std::string> lineage_;
};

}  // namespace codeupipe
