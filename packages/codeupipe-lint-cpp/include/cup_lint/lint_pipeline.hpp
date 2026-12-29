// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/analyze_payload_writes_filter.hpp"
#include "cup_lint/analyze_plain_logic_filter.hpp"
#include "cup_lint/analyze_primitive_names_filter.hpp"
#include "cup_lint/analyze_primitives_per_file_filter.hpp"
#include "cup_lint/analyze_stale_markers_filter.hpp"
#include "cup_lint/analyze_state_reads_filter.hpp"
#include "cup_lint/analyze_steps_filter.hpp"
#include "cup_lint/apply_suppressions_filter.hpp"
#include "cup_lint/collect_files_filter.hpp"
#include "cup_lint/drop_disabled_filter.hpp"
#include "cup_lint/drop_excluded_filter.hpp"
#include "cup_lint/format_report_filter.hpp"
#include "cup_lint/parse_files_filter.hpp"

namespace cup_lint {

/// The linter, as a codeupipe pipeline.
class LintPipeline : public codeupipe::PipelineOf<LintRun> {
 public:
    LintPipeline() {
        add_filter(CollectFilesFilter());              // paths to files
        add_filter(DropExcludedFilter());              // --exclude, lint.exclude
        add_filter(ParseFilesFilter());                // files to tokens and declarations (CUP-I000)
        add_filter(AnalyzeStepsFilter());              // CUP-A003, A005
        add_filter(AnalyzeStateReadsFilter());         // CUP-I003
        add_filter(AnalyzePayloadWritesFilter());      // CUP-I004
        add_filter(AnalyzePrimitivesPerFileFilter());  // CUP-I005
        add_filter(AnalyzePrimitiveNamesFilter());     // CUP-I006, I007
        add_filter(AnalyzePlainLogicFilter());         // CUP-I008, a warning
        add_filter(ApplySuppressionsFilter());
        add_filter(AnalyzeStaleMarkersFilter());  // CUP-I009, a warning
        add_filter(DropDisabledFilter());  // last, so that a comment for a rule that is off is not stale
        add_filter(FormatReportFilter());
    }
};

}  // namespace cup_lint
