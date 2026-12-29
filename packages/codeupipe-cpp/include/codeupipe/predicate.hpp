// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/payload.hpp"

namespace codeupipe {

/// PredicateOf asks a yes-or-no question about the data of a pipeline that carries P. It cannot write to it.
template <class P>
class PredicateOf {
 public:
    virtual ~PredicateOf() = default;
    virtual bool test(const P& payload) const = 0;
};

/// Predicate asks a yes-or-no question about the Payload. Its settings are members, and one Predicate can be
/// used in many Valves.
///
///     class AtLeastPredicate : public codeupipe::Predicate {
///        public:
///         AtLeastPredicate(std::string key, double minimum) : key_(std::move(key)), minimum_(minimum) {}
///         bool test(const codeupipe::Payload& payload) const override {
///             return payload.get(key_).number_or(0) >= minimum_;
///         }
///
///        private:
///         std::string key_;
///         double minimum_;
///     };
using Predicate = PredicateOf<Payload>;

}  // namespace codeupipe
