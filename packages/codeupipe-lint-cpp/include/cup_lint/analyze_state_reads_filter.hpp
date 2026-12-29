// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <string>
#include <string_view>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"
#include "cup_lint/primitives.hpp"
#include "cup_lint/rules.hpp"

namespace cup_lint {

/// Finds a Filter or a Predicate that reads the State of a pipeline: CUP-I003.
///
/// In each method of a Filter or a Predicate, it flags each call .state() with no arguments, on any object,
/// and each use of a member of the class whose type is State. A Tap and a Hook are not checked.
///
/// Reads sources. Writes findings.
struct AnalyzeStateReadsFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        for (const auto& source : run.sources) {
            for (const StepMethod& step : step_methods_in(*source)) {
                if (step.role == "Filter" || step.role == "Predicate") check(*source, step, run.findings);
            }
        }
    }

 private:
    static void check(const LintSource& source, const StepMethod& step, std::vector<Finding>& findings) {
        const std::vector<std::string> members = state_members(source, step.declared);
        const auto at = [&](std::size_t index) { return source.code.at(index); };
        for (std::size_t i = step.method->body->first; i < step.method->body->last; ++i) {
            std::string read;
            if (at(i).is("state") && (at(i - 1).is(".") || at(i - 1).is("->")) && at(i + 1).is("(") &&
                at(i + 2).is(")")) {
                read = std::string(at(i - 1).text) + "state()";
            } else if (at(i).is_word() && !at(i - 1).is(".") && !at(i - 1).is("::") &&
                       std::ranges::find(members, at(i).text) != members.end()) {
                read = at(i).text;
            }
            if (read.empty()) continue;
            findings.push_back(make_finding(source, i, "CUP-I003",
                                            step.role + " `" + step.type +
                                                "` reads the State of a pipeline in `" + step.method->name +
                                                "`: `" + read + "`"));
        }
    }

    static std::vector<std::string> state_members(const LintSource& source, const cup_syntax::Class* type) {
        std::vector<std::string> found;
        if (type == nullptr) return found;
        for (const cup_syntax::Variable& member : type->variables) {
            for (std::size_t i = member.type.first; i < member.type.last; ++i) {
                // "Shop::State::Kind" and "std::vector<State>" are other types.
                const bool whole = !source.code.at(i + 1).is("::") && !source.code.at(i + 1).is(">");
                if (source.code.at(i).is("State") && whole) found.push_back(member.name);
            }
        }
        return found;
    }
};

}  // namespace cup_lint
