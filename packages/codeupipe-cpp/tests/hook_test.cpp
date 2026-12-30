// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "codeupipe/hook.hpp"

#include "check.hpp"
#include "steps_test.hpp"

using codeupipe::Pipeline;

TEST(the_events_of_a_run) {
    Labels events;
    Pipeline pipeline;
    pipeline.use_hook(RecordHook(&events));
    pipeline.add_filter(AddFilter(1));
    pipeline.add_tap(FailTap());
    pipeline.add_valve(FlagPredicate(), SetFilter("a", 1));
    pipeline.run({});
    CHECK_EQ(events, Labels{"before:", "before:AddFilter", "after:AddFilter", "before:SetFilter",
                            "after:SetFilter", "after:"});
}

TEST(a_failure_is_told_for_the_step_and_then_for_the_pipeline) {
    Labels events;
    Pipeline pipeline;
    pipeline.use_hook(RecordHook(&events));
    pipeline.add_filter(FailFilter());
    CHECK_THROWS(std::out_of_range, "boom", pipeline.run({}));
    CHECK_EQ(events,
             Labels{"before:", "before:FailFilter", "error:FailFilter|boom|half", "error:|boom|half"});
}

struct FailingHook : codeupipe::Hook {
    void after(std::string_view step, const codeupipe::Payload&) const override {
        if (!step.empty()) throw std::out_of_range("hook down");
    }
};

TEST(a_hook_that_fails_around_a_step_fails_that_step) {
    Labels events;
    Pipeline pipeline;
    pipeline.use_hook(RecordHook(&events));
    pipeline.use_hook(FailingHook());
    pipeline.add_filter(AddFilter(1));
    CHECK_THROWS(std::out_of_range, "hook down", pipeline.run({}));
    CHECK_EQ(events, Labels{"before:", "before:AddFilter", "after:AddFilter", "error:AddFilter|hook down",
                            "error:|hook down"});
}

int main() { return check::run(); }
