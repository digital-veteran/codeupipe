// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>

namespace cup_lint {

/// A comment "cup: allow-...". It allows a finding on its line, or on the line below when it is alone.
struct Marker {
    int line = 0;
    int col = 0;
    std::string kind;
    bool alone = false;
};

}  // namespace cup_lint
