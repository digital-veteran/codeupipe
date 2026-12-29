// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/predicate.hpp"

namespace codeupipe {

/// A type of a Payload value, for a KeyPredicate.
enum class KeyType { any, null, boolean, number, string, list, map };

/// KeyPredicate is true when the Payload has the key and its value has the type. With no type the key is only
/// there, also with a null value.
///
///     codeupipe::KeyPredicate("price", codeupipe::KeyType::number)
///
/// It is the one Predicate that the library has. A tool can read which key it is about, which it cannot do
/// for a Predicate of your own.
class KeyPredicate : public Predicate {
 public:
    explicit KeyPredicate(std::string key, KeyType type = KeyType::any) : key_(std::move(key)), type_(type) {}

    bool test(const Payload& payload) const override {
        const Value& value = payload.get(key_);
        switch (type_) {
            case KeyType::null:
                return value.is_null() && payload.has(key_);
            case KeyType::boolean:
                return value.is_bool();
            case KeyType::number:
                return value.is_number();
            case KeyType::string:
                return value.is_string();
            case KeyType::list:
                return value.is_list();
            case KeyType::map:
                return value.is_map();
            case KeyType::any:
                break;
        }
        return payload.has(key_);
    }

    const std::string& key() const { return key_; }
    KeyType type() const { return type_; }

 private:
    std::string key_;
    KeyType type_;
};

}  // namespace codeupipe
