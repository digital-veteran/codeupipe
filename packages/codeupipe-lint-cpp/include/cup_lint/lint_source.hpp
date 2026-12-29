// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <vector>

#include "cup_lint/marker.hpp"
#include "cup_syntax/declarations.hpp"
#include "cup_syntax/token.hpp"

namespace cup_lint {

/// A file that was read: its tokens, what it declares, and its markers.
struct LintSource {
    cup_syntax::Source code;
    cup_syntax::Declarations declarations;
    std::vector<Marker> markers;
};

}  // namespace cup_lint
