// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <exception>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"

namespace cup_ops {

/// Records each event and its step. Events of the pipeline itself have an empty step.
struct RecordHook : codeupipe::Hook {
    using Events = std::vector<std::pair<std::string, std::string>>;
    Events* events;

    explicit RecordHook(Events* events_) : events(events_) {}

    void before(std::string_view step, const codeupipe::Payload&) const override {
        events->emplace_back("before", step);
    }
    void after(std::string_view step, const codeupipe::Payload&) const override {
        events->emplace_back("after", step);
    }
    void on_error(std::string_view step, std::exception_ptr, const codeupipe::Payload&) const override {
        events->emplace_back("error", step);
    }
};

}  // namespace cup_ops
