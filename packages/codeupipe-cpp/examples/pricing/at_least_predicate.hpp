// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

/// A Predicate: it asks a yes-or-no question and changes nothing.
class AtLeastPredicate : public codeupipe::Predicate {
 public:
    AtLeastPredicate(std::string key, double minimum) : key_(std::move(key)), minimum_(minimum) {}

    bool test(const codeupipe::Payload& payload) const override {
        return payload.get(key_).number_or(0) >= minimum_;
    }

 private:
    std::string key_;
    double minimum_;
};
