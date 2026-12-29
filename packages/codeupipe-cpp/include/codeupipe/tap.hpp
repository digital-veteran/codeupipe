// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/payload.hpp"

namespace codeupipe {

/// TapOf reads the data of a pipeline that carries P as it goes by. It cannot write to it. An exception never
/// stops the run: State records it under the label of the Tap, and Hooks are not told.
template <class P>
class TapOf {
 public:
    virtual ~TapOf() = default;
    virtual void observe(const P& payload) const = 0;
};

/// Tap reads the Payload as it goes by, to log it or to send it somewhere.
using Tap = TapOf<Payload>;

}  // namespace codeupipe
