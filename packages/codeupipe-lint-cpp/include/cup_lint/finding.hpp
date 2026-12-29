// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>

namespace cup_lint {

/// One finding, at a place.
struct Finding {
    std::string path;
    int line = 0;
    int col = 0;
    std::string rule;
    std::string slug;
    std::string message;
    /// The line of the add_... call around the finding, or 0 when it is that of the finding.
    int call_line = 0;
    bool warning = false;

    std::string format() const {
        return path + ":" + std::to_string(line) + ":" + std::to_string(col) + "  " + rule + " " + slug +
               "  " + message;
    }
};

}  // namespace cup_lint
