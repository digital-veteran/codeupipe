// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "codeupipe/state.hpp"

#include <functional>

#include "check.hpp"
#include "steps_test.hpp"

using codeupipe::Payload;
using codeupipe::Pipeline;
using codeupipe::State;

struct AgainFilter : codeupipe::Filter {
    std::function<void()> again;
    explicit AgainFilter(std::function<void()> f) : again(std::move(f)) {}
    void call(Payload& payload) const override {
        if (!payload.has("inner")) again();
    }
};

TEST(the_caller_gives_the_state) {
    Pipeline pipeline;
    pipeline.add_filter(AddFilter(1));
    State state;
    pipeline.run({}, state);
    CHECK_EQ(state.executed(), Labels{"AddFilter"});
    CHECK_EQ(pipeline.state().executed(), Labels{"AddFilter"});
}

TEST(a_failed_run_keeps_the_steps_before_the_failure) {
    Pipeline pipeline;
    pipeline.add_filter(AddFilter(1));
    pipeline.add_filter(FailFilter());
    State state;
    CHECK_THROWS(std::out_of_range, "boom", pipeline.run({}, state));
    CHECK_EQ(state.executed(), Labels{"AddFilter"});
}

TEST(the_pipeline_has_the_state_of_the_run_that_started_last) {
    Pipeline pipeline;
    State inner;
    pipeline.add_filter(AgainFilter([&] { pipeline.run({{"inner", true}}, inner); }));
    pipeline.add_valve(codeupipe::KeyPredicate("inner"), AddFilter(1));
    State outer;
    pipeline.run({}, outer);
    CHECK_EQ(outer.skipped(), Labels{"AddFilter"});
    CHECK_EQ(inner.executed(), Labels{"AgainFilter", "AddFilter"});
    CHECK_EQ(pipeline.state().skipped(), Labels{});
}

TEST(timing_is_off_by_default) {
    Pipeline pipeline;
    pipeline.add_filter(AddFilter(1));
    pipeline.add_tap(FailTap());
    pipeline.run({});
    CHECK(pipeline.state().timings().empty());
    pipeline.observe(true);
    pipeline.run({});
    CHECK_EQ(pipeline.state().timings().size(), 1U);
    CHECK(pipeline.state().timings().at("AddFilter").count() >= 0);
}

TEST(an_error_that_is_not_a_std_exception_has_a_text) {
    CHECK_EQ(codeupipe::error_message(std::make_exception_ptr(3)), std::string("unknown error"));
    CHECK_EQ(codeupipe::error_message(nullptr), std::string());
}

int main() { return check::run(); }
