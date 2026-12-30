#pragma once

#include "codeupipe/codeupipe.hpp"

/// A Filter with no settings.
struct MarkBulkFilter : codeupipe::Filter {
    void call(codeupipe::Payload& payload) const override { payload.insert("bulk", true); }
};
