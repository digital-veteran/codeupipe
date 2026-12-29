// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <memory>
#include <string>

#include "cup_syntax/declarations.hpp"
#include "cup_syntax/token.hpp"

namespace cup_compile {

/// A file of the pipeline: its tokens, and what it declares.
struct SourceFile {
    cup_syntax::Source code;
    cup_syntax::Declarations declarations;
};

using SourcePtr = std::shared_ptr<const SourceFile>;

}  // namespace cup_compile
