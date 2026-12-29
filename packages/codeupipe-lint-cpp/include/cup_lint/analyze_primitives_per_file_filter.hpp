// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"
#include "cup_lint/primitives.hpp"
#include "cup_lint/rules.hpp"

namespace cup_lint {

/// Finds each primitive after the first in a file: CUP-I005. A file of tests is not checked.
///
/// Reads sources. Writes findings.
struct AnalyzePrimitivesPerFileFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        for (const auto& source : run.sources) {
            if (is_test_file(source->code.path)) continue;
            const std::vector<Primitive> primitives = primitives_in(*source);
            for (std::size_t i = 1; i < primitives.size(); ++i) {
                const Primitive &first = primitives[0], &other = primitives[i];
                run.findings.push_back(make_finding(*source, other.type->name_at, "CUP-I005",
                                                    other.role + " `" + other.type->name +
                                                        "` shares this file with " + first.role + " `" +
                                                        first.type->name + "`"));
            }
        }
    }
};

}  // namespace cup_lint
