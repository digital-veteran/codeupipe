// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <string>
#include <tuple>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"

namespace cup_lint {

/// Gives the findings as sorted report lines, and the exit code.
///
/// A warning is in the report and is counted apart. It does not make the exit code 1, unless the run is
/// strict.
///
/// Reads findings, suppressed, errors and strict. Writes findings (sorted), report, error_report and
/// exit_code.
struct FormatReportFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        std::ranges::stable_sort(run.findings, {}, [](const Finding& one) {
            return std::tuple(one.path, one.line, one.col, one.rule);
        });
        std::size_t warnings = 0;
        run.report.clear();
        for (const Finding& finding : run.findings) {
            if (finding.warning) ++warnings;
            run.report += finding.format() + "\n";
        }
        const std::size_t real = run.findings.size() - warnings;
        run.report += real == 0 ? "No findings" : counted(real, "finding");
        if (!run.suppressed.empty())
            run.report += " (" + std::to_string(run.suppressed.size()) + " suppressed)";
        run.report += ".";
        if (warnings > 0) run.report += " " + counted(warnings, "warning") + ".";
        run.error_report.clear();
        for (const std::string& error : run.errors) run.error_report += "error: " + error + "\n";
        run.exit_code = !run.errors.empty() ? 2 : real > 0 || (warnings > 0 && run.strict) ? 1 : 0;
    }

 private:
    static std::string counted(std::size_t count, const std::string& noun) {
        return std::to_string(count) + " " + noun + (count == 1 ? "" : "s");
    }
};

}  // namespace cup_lint
