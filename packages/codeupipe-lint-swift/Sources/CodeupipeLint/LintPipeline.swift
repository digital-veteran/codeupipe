// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// The linter, as a codeupipe pipeline.
public final class LintPipeline: PipelineOf<LintRun>, @unchecked Sendable {
    public override init() {
        super.init()
        addFilter(CollectFilesFilter())  // paths to files
        addFilter(DropExcludedFilter())  // --exclude, lint.exclude
        addFilter(ParseFilesFilter())  // files to tokens and declarations (CUP-I000)
        addFilter(AnalyzeStepsFilter())  // CUP-A003, A005
        addFilter(AnalyzeStateReadsFilter())  // CUP-I003
        addFilter(AnalyzePrimitivesPerFileFilter())  // CUP-I005
        addFilter(AnalyzePrimitiveNamesFilter())  // CUP-I006, I007
        addFilter(AnalyzePlainLogicFilter())  // CUP-I008, a warning
        addFilter(ApplySuppressionsFilter())
        addFilter(AnalyzeStaleMarkersFilter())  // CUP-I009, a warning
        addFilter(DropDisabledFilter())  // last, so that a comment for a rule that is off is not stale
        addFilter(FormatReportFilter())
    }
}
