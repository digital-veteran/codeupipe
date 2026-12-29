// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <cmath>

#include "codeupipe/codeupipe.hpp"

/// A Filter. Its setting is a member.
class DiscountFilter : public codeupipe::Filter {
 public:
    explicit DiscountFilter(double rate) : rate_(rate) {}

    void call(codeupipe::Payload& payload) const override {
        const double price = payload.get("price").number_or(0);
        payload.insert("price", std::round(price * (1 - rate_) * 100) / 100);
    }

 private:
    double rate_;
};
