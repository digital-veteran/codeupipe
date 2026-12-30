// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"
#include "cup_lint/primitives.hpp"
#include "cup_lint/rules.hpp"

namespace cup_lint {

/// Finds a Tap, a Predicate or a Hook that writes to its payload: CUP-I004.
///
/// These steps get a const payload, so the compiler refuses a plain write. One way is left: a const_cast of
/// the payload, the last parameter.
///
/// Reads sources. Writes findings.
struct AnalyzePayloadWritesFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        for (const auto& source : run.sources) {
            for (const StepMethod& step : step_methods_in(*source)) {
                if (step.role != "Filter" && step.role != "Pipeline") check(*source, step, run.findings);
            }
        }
    }

 private:
    static void check(const LintSource& source, const StepMethod& step, std::vector<Finding>& findings) {
        if (step.method->parameters.empty() || step.method->parameters.back().name.empty()) return;
        const std::string& payload = step.method->parameters.back().name;
        const cup_syntax::Source& code = source.code;
        for (std::size_t i = step.method->body->first; i < step.method->body->last; ++i) {
            if (!code.at(i).is("const_cast")) continue;
            std::size_t open = i;
            while (open < step.method->body->last && !code.at(open).is("(")) ++open;
            if (open == step.method->body->last) break;
            const std::size_t given = code.at(open + 1).is("&") ? open + 2 : open + 1;
            if (!code.at(given).is(payload)) continue;
            const std::string text = cup_syntax::line_of(code, {i, code.pairs.at(open) + 1});
            findings.push_back(make_finding(source, i, "CUP-I004",
                                            step.role + " `" + step.type + "` writes to its payload in `" +
                                                step.method->name + "`: `" + text + "`"));
        }
    }
};

}  // namespace cup_lint
