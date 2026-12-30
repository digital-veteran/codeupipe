// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <string_view>

namespace cup_compile {

/// The parts of a module that are the same for each pipeline. {Data} is the name of the struct.
inline constexpr std::string_view support_state = R"cup(
/// A Tap error that State keeps.
struct StepFailure {
    std::string label;
    std::exception_ptr error;
};

/// What happened in one run of run_observed. A run empties it first.
struct State {
    std::vector<std::string> executed;
    std::vector<std::string> skipped;
    std::vector<StepFailure> errors;
    /// Set it to true to have timings.
    bool timing = false;
    std::map<std::string, std::chrono::duration<double>> timings;
};

/// Sees the lifecycle of a run, as a Hook does. step is "" for the pipeline itself.
class Observer {
 public:
    virtual ~Observer() = default;
    virtual void before(std::string_view /*step*/, const {Data}& /*data*/) const {}
    virtual void after(std::string_view /*step*/, const {Data}& /*data*/) const {}
    virtual void on_error(std::string_view /*step*/, std::exception_ptr /*error*/, const {Data}& /*data*/) const {}
};

/// Tells the State and the observers of each step.
class cup_watch {
 public:
    cup_watch(State& state, std::vector<const Observer*> observers, const {Data}& data)
        : state_(state), observers_(std::move(observers)), data_(data) {
        state_ = State{{}, {}, {}, state.timing, {}};
        for (const Observer* one : observers_) one->before("", data_);
    }
    void end() const {
        for (const Observer* one : observers_) one->after("", data_);
    }

    template <class Work>
    void tap(const char* label, Work work) const {
        try {
            work();
        } catch (...) {
            state_.errors.push_back({label, std::current_exception()});
        }
        state_.executed.emplace_back(label);
    }

    /// work gives false for a step that is skipped.
    template <class Work>
    void step(const char* label, Work work) const {
        const auto started = std::chrono::steady_clock::now();
        const auto time = [&] {
            if (state_.timing) state_.timings[label] = std::chrono::steady_clock::now() - started;
        };
        // An observer that throws in before or after fails the step, as a Hook does.
        try {
            for (const Observer* one : observers_) one->before(label, data_);
            const bool ran = work();
            (ran ? state_.executed : state_.skipped).emplace_back(label);
            for (const Observer* one : observers_) one->after(label, data_);
        } catch (...) {
            const std::exception_ptr error = std::current_exception();
            time();
            for (const Observer* one : observers_) one->on_error(label, error, data_);
            for (const Observer* one : observers_) one->on_error("", error, data_);
            throw;
        }
        time();
    }

 private:
    State& state_;
    std::vector<const Observer*> observers_;
    const {Data}& data_;
};
)cup";

inline constexpr std::string_view support_need = R"cup(
/// The value of a key that must be there, as as_number() of a Payload value has it.
template <class T>
const T& cup_need(const std::optional<T>& field, const char* wanted) {
    if (!field) throw std::invalid_argument(std::string("the value is not ") + wanted + ", it is null");
    return *field;
}
)cup";

inline constexpr std::string_view support_get = R"cup(
/// The value of a key, or null when it is absent, as get(key) of a Payload has it.
inline const Value& cup_get(const std::optional<Value>& field) {
    static const Value absent;
    return field ? *field : absent;
}
template <class T>
Value cup_get(const std::optional<T>& field, Value fallback) {
    return field ? Value(*field) : std::move(fallback);
}
template <class T>
    requires(!std::same_as<T, Value>)
Value cup_get(const std::optional<T>& field) {
    return field ? Value(*field) : Value();
}
)cup";

}  // namespace cup_compile
