// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// codeupipe writes a program as a pipeline of small steps.
///
/// A Payload carries the data. A Filter changes it, a Predicate asks a
/// yes-or-no question about it, a Valve joins a Predicate to a Filter, a Tap
/// reads it as it goes by, a Hook sees the lifecycle of a run, and State
/// records what happened. A Pipeline runs the steps in order.
///
/// The contract of these eight primitives is conformance/API.md in the
/// repository, and the same conformance cases judge every runtime.
#pragma once

#include "codeupipe/filter.hpp"
#include "codeupipe/hook.hpp"
#include "codeupipe/key_predicate.hpp"
#include "codeupipe/payload.hpp"
#include "codeupipe/pipeline.hpp"
#include "codeupipe/pipeline_data.hpp"
#include "codeupipe/predicate.hpp"
#include "codeupipe/state.hpp"
#include "codeupipe/step_label.hpp"
#include "codeupipe/tap.hpp"
#include "codeupipe/value.hpp"
