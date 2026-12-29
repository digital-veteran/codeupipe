// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"

namespace cup_lint {

/// Drops the findings of the rules that are switched off.
///
/// Reads disable. Writes findings.
struct DropDisabledFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        std::erase_if(run.findings, [&](const Finding& finding) {
            return std::ranges::find(run.disable, finding.rule) != run.disable.end();
        });
    }
};

}  // namespace cup_lint
