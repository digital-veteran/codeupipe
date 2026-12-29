// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <chrono>
#include <exception>
#include <map>
#include <string>
#include <utility>
#include <vector>

namespace codeupipe {

/// The text of an exception: its what(), or "unknown error" for one that is not a std::exception.
inline std::string error_message(const std::exception_ptr& error) {
    try {
        if (error) std::rethrow_exception(error);
    } catch (const std::exception& found) {
        return found.what();
    } catch (...) {
        return "unknown error";
    }
    return "";
}

/// An error that State keeps: the label of the step that failed, and the exception itself.
struct StepFailure {
    std::string label;
    std::exception_ptr error;

    std::string message() const { return error_message(error); }
};

template <class P>
class PipelineOf;

/// State records what happened in one run: the steps that executed, the steps that a Valve skipped, the
/// errors, and the time of each step when timing is on.
///
/// A State belongs to one run. Give one to Pipeline::run, or read the State of the run that started last with
/// Pipeline::state. A failed run keeps the steps that completed before the failure.
class State {
 public:
    using Seconds = std::chrono::duration<double>;

    const std::vector<std::string>& executed() const { return executed_; }
    const std::vector<std::string>& skipped() const { return skipped_; }
    const std::vector<StepFailure>& errors() const { return errors_; }
    /// The time of each step, by label, when timing is on.
    const std::map<std::string, Seconds>& timings() const { return timings_; }

 private:
    template <class P>
    friend class PipelineOf;

    std::vector<std::string> executed_;
    std::vector<std::string> skipped_;
    std::vector<StepFailure> errors_;
    std::map<std::string, Seconds> timings_;
};

}  // namespace codeupipe
