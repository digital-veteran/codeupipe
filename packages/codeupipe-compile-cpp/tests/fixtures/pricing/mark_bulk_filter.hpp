// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/codeupipe.hpp"

/// A Filter with no settings.
struct MarkBulkFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override { payload.insert("bulk", true); }
};
