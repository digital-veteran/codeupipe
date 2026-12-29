// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <utility>

#include "codeupipe/codeupipe.hpp"
#include "sink.hpp"

namespace cup_ops {

/// Runs the pipeline that it is in one more time, with input and a new State.
struct RunAgainFilter : codeupipe::Filter {
    Sink* sink;
    codeupipe::Value::Map input;

    RunAgainFilter(Sink* sink_, codeupipe::Value::Map input_) : sink(sink_), input(std::move(input_)) {}

    void call(codeupipe::Payload& payload) const override {
        if (!payload.get("inner").bool_or(false)) sink->run_again(input);
    }
};

}  // namespace cup_ops
