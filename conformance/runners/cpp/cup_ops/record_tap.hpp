// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <utility>

#include "codeupipe/codeupipe.hpp"
#include "sink.hpp"

namespace cup_ops {

/// Adds get(key) to the tap log.
struct RecordTap : codeupipe::Tap {
    Sink* sink;
    std::string key;

    RecordTap(Sink* sink_, std::string key_) : sink(sink_), key(std::move(key_)) {}

    void observe(const codeupipe::Payload& payload) const override { sink->taps.push_back(payload.get(key)); }
};

}  // namespace cup_ops
