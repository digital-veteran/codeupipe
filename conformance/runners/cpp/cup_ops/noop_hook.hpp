#pragma once

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// A Hook that does nothing, for the benchmark.
struct NoopHook : codeupipe::Hook {};

}  // namespace cup_ops
