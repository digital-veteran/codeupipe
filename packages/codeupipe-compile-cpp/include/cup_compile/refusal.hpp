// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <stdexcept>
#include <string>

#include "cup_compile/source_file.hpp"

namespace cup_compile {

/// The compiler cannot keep the output the same, so it writes nothing. The text names the place.
struct Refusal : std::runtime_error {
    using std::runtime_error::runtime_error;

    Refusal(const SourceFile& file, std::size_t token, const std::string& message)
        : std::runtime_error(file.code.path + ":" + std::to_string(file.code.at(token).line) + ":" +
                             std::to_string(file.code.at(token).col) + ": " + message) {}
};

}  // namespace cup_compile
