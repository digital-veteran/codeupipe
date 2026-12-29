// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// A named pipeline, for a pipeline that is a step of another. The runner adds the steps of the case to it.
struct NestedPipeline : codeupipe::Pipeline {};

}  // namespace cup_ops
