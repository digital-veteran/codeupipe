// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <memory>
#include <string>
#include <utility>
#include <vector>

#include "cup_lint/finding.hpp"
#include "cup_lint/lint_source.hpp"

namespace cup_lint {

/// What the lint pipeline carries from step to step: the input of a run, and what each step adds.
struct LintRun {
    /// The files or directories to check.
    std::vector<std::string> paths;
    /// Globs. A file that matches one is not checked.
    std::vector<std::string> exclude;
    /// The rule ids that are switched off.
    std::vector<std::string> disable;
    /// A warning fails the run too.
    bool strict = false;

    /// The C++ files under paths (CollectFilesFilter).
    std::vector<std::string> files;
    /// The files that were read (ParseFilesFilter). A source does not change, so a copy of the run shares it.
    std::vector<std::shared_ptr<const LintSource>> sources;
    std::vector<Finding> findings;
    /// The findings that a comment allowed (ApplySuppressionsFilter).
    std::vector<Finding> suppressed;
    /// The path and the line of each comment that allowed a finding.
    std::vector<std::pair<std::string, int>> used_markers;
    /// Each path that could not be read: the check is not complete.
    std::vector<std::string> errors;
    /// The text for stdout and for stderr (FormatReportFilter).
    std::string report;
    std::string error_report;
    /// 0 for no findings, 1 for findings, 2 when a path could not be read.
    int exit_code = 0;

    LintRun copy() const { return *this; }
};

}  // namespace cup_lint
