// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.PipelineOf

/** The linter, as a codeupipe pipeline. */
class LintPipeline : PipelineOf<LintRun>() {
    init {
        addFilter(CollectFilesFilter()) // paths to files
        addFilter(DropExcludedFilter()) // --exclude, lint.exclude
        addFilter(ParseFilesFilter()) // files to tokens and declarations (CUP-I000)
        addFilter(AnalyzeStepsFilter()) // CUP-A003, A005, A009
        addFilter(AnalyzeStateReadsFilter()) // CUP-I003
        addFilter(AnalyzePayloadWritesFilter()) // CUP-I004
        addFilter(AnalyzePrimitivesPerFileFilter()) // CUP-I005
        addFilter(AnalyzePrimitiveNamesFilter()) // CUP-I006, I007
        addFilter(AnalyzePlainLogicFilter()) // CUP-I008, a warning
        addFilter(ApplySuppressionsFilter())
        addFilter(AnalyzeStaleMarkersFilter()) // CUP-I009, a warning
        addFilter(DropDisabledFilter()) // last, so that a comment for a rule that is off is not stale
        addFilter(FormatReportFilter())
    }
}
