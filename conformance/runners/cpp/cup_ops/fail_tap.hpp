// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <stdexcept>
#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Fails with message.
struct FailTap : codeupipe::Tap {
    std::string message;

    explicit FailTap(std::string message_) : message(std::move(message_)) {}

    void observe(const codeupipe::Payload&) const override { throw std::runtime_error(message); }
};

}  // namespace cup_ops
