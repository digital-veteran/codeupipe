// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#include "codeupipe/pipeline.hpp"

#include <thread>

#include "check.hpp"
#include "steps_test.hpp"

using codeupipe::Payload;
using codeupipe::Pipeline;
using codeupipe::State;
using codeupipe::Value;

struct InnerPipeline : Pipeline {
    InnerPipeline() {
        add_filter(AddFilter(1));
        add_filter(AddFilter(10));
    }
};

struct FailingPipeline : Pipeline {
    FailingPipeline() {
        add_filter(AddFilter(1));
        add_filter(FailFilter());
    }
};

TEST(steps_run_in_order_on_a_copy_of_the_input) {
    Pipeline pipeline;
    pipeline.add_filter(SetFilter("n", 1));
    pipeline.add_filter(AddFilter(2));
    const Payload input{{"keep", "me"}, {"n", 9}};
    CHECK_EQ(pipeline.run(input).to_dict(), Value::Map{{"keep", "me"}, {"n", 3}});
    CHECK_EQ(input.get("n"), Value(9));
}

TEST(a_failure_is_the_exception_of_the_step_itself) {
    Pipeline pipeline;
    pipeline.add_filter(FailFilter());
    pipeline.add_filter(AddFilter(1));
    CHECK_THROWS(std::out_of_range, "boom", pipeline.run({}));
    CHECK_EQ(pipeline.state().executed(), Labels{});
}

TEST(a_valve_runs_its_filter_only_when_the_predicate_is_true) {
    Pipeline pipeline;
    pipeline.add_valve(FlagPredicate(), AddFilter(1));
    CHECK_EQ(pipeline.run({{"flag", true}, {"n", 1}}).get("n"), Value(2));
    CHECK_EQ(pipeline.run({{"flag", false}, {"n", 1}}).get("n"), Value(1));
    CHECK_EQ(pipeline.state().skipped(), Labels{"AddFilter"});
}

TEST(a_tap_failure_is_recorded_and_the_run_goes_on) {
    Pipeline pipeline;
    pipeline.add_tap(FailTap());
    pipeline.add_filter(AddFilter(1));
    CHECK_EQ(pipeline.run({}).get("n"), Value(1));
    const State state = pipeline.state();
    CHECK_EQ(state.executed(), Labels{"FailTap", "AddFilter"});
    CHECK_EQ(state.errors().size(), 1U);
    CHECK_EQ(state.errors()[0].label, std::string("FailTap"));
    CHECK_EQ(state.errors()[0].message(), std::string("sink down"));
}

TEST(a_nested_pipeline_is_one_step_with_the_label_of_its_class) {
    Pipeline pipeline;
    pipeline.add_pipeline(InnerPipeline());
    pipeline.add_pipeline(Pipeline());  // cup: allow-anonymous the label of a plain Pipeline
    CHECK_EQ(pipeline.run({}).get("n"), Value(11));
    CHECK_EQ(pipeline.state().executed(), Labels{"InnerPipeline", "Pipeline"});
}

TEST(a_nested_failure_leaves_the_outer_data_as_it_was) {
    std::vector<Payload> seen;
    struct SeenHook : codeupipe::Hook {
        std::vector<Payload>* at;
        explicit SeenHook(std::vector<Payload>* s) : at(s) {}
        void on_error(std::string_view, std::exception_ptr, const Payload& p) const override {
            at->push_back(p);
        }
    };
    Pipeline pipeline;
    pipeline.add_pipeline(FailingPipeline());
    pipeline.use_hook(SeenHook(&seen));
    CHECK_THROWS(std::out_of_range, "boom", pipeline.run({{"n", 5}}));
    CHECK_EQ(seen.at(0).to_dict(), Value::Map{{"n", 5}});
}

TEST(a_second_use_of_a_label_gets_a_number) {
    Pipeline pipeline;
    pipeline.add_filter(AddFilter(1));
    pipeline.add_valve(FlagPredicate(), AddFilter(1));
    pipeline.add_filter(std::make_shared<const AddFilter>(1));
    CHECK_EQ(pipeline.labels(), Labels{"AddFilter", "AddFilter#2", "AddFilter#3"});
}

TEST(lineage_is_kept_when_it_is_on) {
    Pipeline pipeline;
    pipeline.add_filter(AddFilter(1));
    pipeline.add_filter(AddFilter(1));
    CHECK_EQ(pipeline.run({}).lineage(), Labels{});
    pipeline.observe(false, true);
    CHECK_EQ(pipeline.run({}).lineage(), Labels{"AddFilter", "AddFilter#2"});
}

TEST(a_null_step_is_refused_when_it_is_added) {
    Pipeline pipeline;
    CHECK_THROWS(std::invalid_argument, "add_filter was given a null step",
                 pipeline.add_filter(std::shared_ptr<const codeupipe::Filter>()));
    CHECK_EQ(pipeline.labels(), Labels{});
}

TEST(a_pipeline_runs_from_many_threads_at_the_same_time) {
    Pipeline pipeline;
    for (int i = 0; i < 20; ++i) pipeline.add_filter(AddFilter(1));
    std::vector<double> results(8);
    std::vector<State> states(8);
    std::vector<std::thread> threads;
    for (std::size_t i = 0; i < results.size(); ++i) {
        threads.emplace_back([&, i] {
            for (int turn = 0; turn < 50; ++turn) {
                State state;
                results[i] = pipeline.run({{"n", i}}, state).get("n").as_number();
                states[i] = state;
            }
        });
    }
    for (std::thread& thread : threads) thread.join();
    for (std::size_t i = 0; i < results.size(); ++i) {
        CHECK_EQ(results[i], static_cast<double>(i) + 20);
        CHECK_EQ(states[i].executed().size(), 20U);
    }
}

int main() { return check::run(); }
