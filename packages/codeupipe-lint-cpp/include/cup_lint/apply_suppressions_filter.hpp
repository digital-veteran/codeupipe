// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"

namespace cup_lint {

/// Drops the findings that a comment allows.
///
/// "// cup: allow-anonymous" allows a CUP-A finding. "allow-state-read", "allow-shared-file", "allow-name"
/// and "allow-plain" allow a CUP-I finding. The comment is on the line of the finding, on the line of the
/// add_... call around it, or alone on the line directly above. Any text can follow the marker.
///
/// Reads findings and sources. Writes findings (kept), suppressed (dropped) and used_markers.
struct ApplySuppressionsFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        std::vector<Finding> kept;
        for (Finding& finding : run.findings) {
            bool allowed = false;
            for (const auto& source : run.sources) {
                if (source->code.path != finding.path) continue;
                for (const Marker& marker : source->markers) {
                    if (!allows(marker, finding)) continue;
                    allowed = true;
                    run.used_markers.emplace_back(finding.path, marker.line);
                }
            }
            (allowed ? run.suppressed : kept).push_back(std::move(finding));
        }
        run.findings = std::move(kept);
    }

 private:
    static bool allows(const Marker& marker, const Finding& finding) {
        const bool near = marker.line == finding.line ||
                          (finding.call_line != 0 && marker.line == finding.call_line) ||
                          (marker.alone && marker.line + 1 == finding.line);
        if (!near) return false;
        if (finding.rule.starts_with("CUP-A")) return marker.kind == "allow-anonymous";
        return marker.kind == "allow-state-read" || marker.kind == "allow-shared-file" ||
               marker.kind == "allow-name" || marker.kind == "allow-plain";
    }
};

}  // namespace cup_lint
