// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <chrono>
#include <concepts>
#include <cstdint>
#include <exception>
#include <map>
#include <memory>
#include <mutex>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <variant>
#include <vector>

#include "codeupipe/filter.hpp"
#include "codeupipe/hook.hpp"
#include "codeupipe/pipeline_data.hpp"
#include "codeupipe/predicate.hpp"
#include "codeupipe/state.hpp"
#include "codeupipe/step_label.hpp"
#include "codeupipe/tap.hpp"

namespace codeupipe {

/// PipelineOf runs steps in order, on data of the type P.
///
/// A named pipeline is a class of your own that adds its steps in its constructor. Its label is its name:
///
///     class PricingPipeline : public codeupipe::Pipeline {
///        public:
///         PricingPipeline() {
///             add_filter(DiscountFilter(0.1));
///             add_valve(AtLeastPredicate("qty", 10), MarkBulkFilter());
///             add_tap(AuditTap());
///         }
///     };
///
/// Add the steps before the first run. A Pipeline can then be run from many threads at the same time, and
/// each run writes into a State of its own.
template <class P>
class PipelineOf {
    static_assert(PipelineData<P>,
                  "the data of a pipeline needs copy() const, which gives a value of its own");

 public:
    PipelineOf() = default;
    PipelineOf(PipelineOf&&) noexcept = default;
    PipelineOf& operator=(PipelineOf&&) noexcept = default;
    PipelineOf(const PipelineOf&) = delete;
    PipelineOf& operator=(const PipelineOf&) = delete;
    virtual ~PipelineOf() = default;

    template <std::derived_from<FilterOf<P>> F>
    void add_filter(F filter) {
        add_filter(std::make_shared<const F>(std::move(filter)));
    }
    /// For a step whose type is known only at run time.
    void add_filter(std::shared_ptr<const FilterOf<P>> filter) {
        std::string label = label_at("add_filter", filter);
        push(std::move(label), std::move(filter));
    }

    /// The filter runs only when the predicate is true. The label is that of the filter.
    template <std::derived_from<PredicateOf<P>> Q, std::derived_from<FilterOf<P>> F>
    void add_valve(Q predicate, F filter) {
        add_valve(std::make_shared<const Q>(std::move(predicate)),
                  std::make_shared<const F>(std::move(filter)));
    }
    void add_valve(std::shared_ptr<const PredicateOf<P>> predicate,
                   std::shared_ptr<const FilterOf<P>> filter) {
        label_at("add_valve", predicate);
        std::string label = label_at("add_valve", filter);
        push(std::move(label), Valve{std::move(predicate), std::move(filter)});
    }

    template <std::derived_from<TapOf<P>> T>
    void add_tap(T tap) {
        add_tap(std::make_shared<const T>(std::move(tap)));
    }
    void add_tap(std::shared_ptr<const TapOf<P>> tap) {
        std::string label = label_at("add_tap", tap);
        push(std::move(label), std::move(tap));
    }

    /// The nested pipeline is one step, with a State of its own.
    template <std::derived_from<PipelineOf<P>> N>
    void add_pipeline(N pipeline) {
        add_pipeline(std::make_shared<const N>(std::move(pipeline)));
    }
    void add_pipeline(std::shared_ptr<const PipelineOf<P>> pipeline) {
        std::string label = label_at("add_pipeline", pipeline);
        if (label == "PipelineOf") label = "Pipeline";
        push(std::move(label), std::move(pipeline));
    }

    template <std::derived_from<HookOf<P>> H>
    void use_hook(H hook) {
        use_hook(std::make_shared<const H>(std::move(hook)));
    }
    void use_hook(std::shared_ptr<const HookOf<P>> hook) {
        label_at("use_hook", hook);
        hooks_.push_back(std::move(hook));
    }

    /// Turns timing (the time of each step, in State) and lineage (labels on the data) on or off. Both are
    /// off by default. A type of your own keeps lineage only if it has stamp(label).
    void observe(bool timing, bool lineage = false) {
        timing_ = timing;
        lineage_ = lineage;
    }

    /// The label of each step, in order.
    std::vector<std::string> labels() const {
        std::vector<std::string> labels;
        for (const Step& step : steps_) labels.push_back(step.label);
        return labels;
    }

    /// Runs the steps in order on a copy of input, and gives the result.
    ///
    /// A failure of a Filter stops the run: the Hooks see it, and run throws that same exception. A failure
    /// of a Tap is recorded in State and the run goes on.
    P run(const P& input) const {
        State state;
        return run(input, state);
    }
    /// The same run, writing into the State of the caller. A caller with more than one run at a time gives
    /// each run its own.
    P run(const P& input, State& state) const {
        const std::uint64_t ticket = runs_->start();
        P payload = input.copy();
        try {
            run_steps(payload, state);
        } catch (...) {
            runs_->end(ticket, state);
            throw;
        }
        runs_->end(ticket, state);
        return payload;
    }

    /// The State of the run that started last, once it has ended.
    State state() const {
        const std::lock_guard lock(runs_->guard);
        return runs_->last;
    }

 private:
    using Clock = std::chrono::steady_clock;

    struct Valve {
        std::shared_ptr<const PredicateOf<P>> predicate;
        std::shared_ptr<const FilterOf<P>> filter;
    };
    struct Step {
        std::string label;
        std::variant<std::shared_ptr<const FilterOf<P>>, Valve, std::shared_ptr<const TapOf<P>>,
                     std::shared_ptr<const PipelineOf<P>>>
            work;
    };
    struct Runs {
        std::mutex guard;
        std::uint64_t started = 0;
        State last;

        std::uint64_t start() {
            const std::lock_guard lock(guard);
            return ++started;
        }
        // A run that started later (in this run, or in another thread) has the State of the pipeline.
        void end(std::uint64_t ticket, const State& state) {
            const std::lock_guard lock(guard);
            if (ticket == started) last = state;
        }
    };

    template <class T>
    static std::string label_at(const char* method, const std::shared_ptr<const T>& step) {
        if (!step) throw std::invalid_argument(std::string(method) + " was given a null step");
        const T& made = *step;
        return label_of(typeid(made));
    }

    // The second use of a label in one pipeline is "AddFilter#2".
    template <class Work>
    void push(std::string label, Work work) {
        if (const int count = ++uses_[label]; count > 1) label += "#" + std::to_string(count);
        steps_.push_back(Step{std::move(label), std::move(work)});
    }

    void run_steps(P& payload, State& state) const {
        tell([&](const HookOf<P>& hook) { hook.before("", payload); });
        for (const Step& step : steps_) {
            if (const auto* tap = std::get_if<std::shared_ptr<const TapOf<P>>>(&step.work)) {
                try {
                    (*tap)->observe(payload);
                } catch (...) {
                    state.errors_.push_back({step.label, std::current_exception()});
                }
                state.executed_.push_back(step.label);
                continue;
            }
            run_step(step, payload, state);
        }
        tell([&](const HookOf<P>& hook) { hook.after("", payload); });
    }

    void run_step(const Step& step, P& payload, State& state) const {
        const Clock::time_point started = timing_ ? Clock::now() : Clock::time_point();
        const auto time = [&] {
            if (timing_) state.timings_[step.label] = Clock::now() - started;
        };
        // A Hook that throws in before or after fails the step, as in the other runtimes.
        try {
            tell([&](const HookOf<P>& hook) { hook.before(step.label, payload); });
            const bool ran = work(step, payload);
            (ran ? state.executed_ : state.skipped_).push_back(step.label);
            tell([&](const HookOf<P>& hook) { hook.after(step.label, payload); });
        } catch (...) {
            const std::exception_ptr error = std::current_exception();
            time();
            // The failing step first, then the pipeline: on_error fires at both levels, as before and after
            // do.
            tell([&](const HookOf<P>& hook) { hook.on_error(step.label, error, payload); });
            tell([&](const HookOf<P>& hook) { hook.on_error("", error, payload); });
            throw;
        }
        time();
        if constexpr (KeepsLineage<P>) {
            if (lineage_) payload.stamp(step.label);
        }
    }

    // False for a Valve that skipped its Filter.
    static bool work(const Step& step, P& payload) {
        if (const auto* filter = std::get_if<std::shared_ptr<const FilterOf<P>>>(&step.work)) {
            (*filter)->call(payload);
        } else if (const auto* valve = std::get_if<Valve>(&step.work)) {
            if (!valve->predicate->test(payload)) return false;
            valve->filter->call(payload);
        } else {
            // A run of its own, with its own State: a failure inside leaves this data as it was.
            payload = std::get<std::shared_ptr<const PipelineOf<P>>>(step.work)->run(payload);
        }
        return true;
    }

    template <class Event>
    void tell(Event event) const {
        for (const auto& hook : hooks_) event(*hook);
    }

    std::vector<Step> steps_;
    std::vector<std::shared_ptr<const HookOf<P>>> hooks_;
    std::map<std::string, int> uses_;
    bool timing_ = false;
    bool lineage_ = false;
    std::unique_ptr<Runs> runs_ = std::make_unique<Runs>();
};

/// Pipeline runs steps in order on a Payload.
using Pipeline = PipelineOf<Payload>;

}  // namespace codeupipe
