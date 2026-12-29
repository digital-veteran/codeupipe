// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <utility>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"
#include "cup_lint/rules.hpp"

namespace cup_lint {

/// Finds a "cup: allow-..." comment that allowed no finding: CUP-I009, a warning.
///
/// A comment stays when the code that it was for is gone or has moved, or when its kind has a spelling error.
///
/// Reads sources and used_markers (from ApplySuppressionsFilter). Writes findings.
struct AnalyzeStaleMarkersFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        for (const auto& source : run.sources) {
            for (const Marker& marker : source->markers) {
                const std::pair place(source->code.path, marker.line);
                if (std::ranges::find(run.used_markers, place) != run.used_markers.end()) continue;
                run.findings.push_back(make_finding(source->code.path, marker.line, marker.col, "CUP-I009",
                                                    "The comment `cup: " + marker.kind + "` allows nothing"));
            }
        }
    }
};

}  // namespace cup_lint
