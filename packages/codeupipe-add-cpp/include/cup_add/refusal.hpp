// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <stdexcept>
#include <string>

namespace cup_add {

/// The command cannot do what it was asked, and writes nothing. exit_code is 1 when a file exists, and 2 when
/// the arguments cannot be used (conformance/ADD.md).
struct Refusal : std::runtime_error {
    explicit Refusal(const std::string& message, int exit_code_ = 2)
        : std::runtime_error(message), exit_code(exit_code_) {}
    int exit_code;
};

}  // namespace cup_add
