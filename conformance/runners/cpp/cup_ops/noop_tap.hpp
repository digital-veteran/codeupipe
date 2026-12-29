// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Does nothing.
struct NoopTap : codeupipe::Tap {
    void observe(const codeupipe::Payload&) const override {}
};

}  // namespace cup_ops
