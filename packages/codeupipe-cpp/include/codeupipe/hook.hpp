// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <exception>
#include <string_view>

#include "codeupipe/payload.hpp"

namespace codeupipe {

/// HookOf sees the lifecycle of a run of a pipeline that carries P. It cannot write to the data. Override
/// only the methods that you need.
///
/// step is the label of the step, or "" for the pipeline itself. On success: before(""), then before and
/// after for each Filter or Valve, then after(""). On a Filter failure: on_error for the step, then
/// on_error(""), and no after. Taps get no events. A Hook that throws in before or after of a step fails that
/// step.
template <class P>
class HookOf {
 public:
    virtual ~HookOf() = default;
    virtual void before(std::string_view /*step*/, const P& /*payload*/) const {}
    virtual void after(std::string_view /*step*/, const P& /*payload*/) const {}
    /// error is the exception itself. error_message(error) gives its text.
    virtual void on_error(std::string_view /*step*/, std::exception_ptr /*error*/,
                          const P& /*payload*/) const {}
};

/// Hook sees the lifecycle of a run of a pipeline that carries a Payload.
using Hook = HookOf<Payload>;

}  // namespace codeupipe
