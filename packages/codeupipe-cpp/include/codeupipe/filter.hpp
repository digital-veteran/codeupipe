// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/payload.hpp"

namespace codeupipe {

/// FilterOf changes the data of a pipeline that carries P. A failure is an exception, and it stops the run.
template <class P>
class FilterOf {
 public:
    virtual ~FilterOf() = default;
    virtual void call(P& payload) const = 0;
};

/// Filter changes the Payload. It is the only step that writes.
///
///     struct MarkBulkFilter : codeupipe::Filter {
///         void call(codeupipe::Payload& payload) const override { payload.insert("bulk", true); }
///     };
using Filter = FilterOf<Payload>;

}  // namespace codeupipe
