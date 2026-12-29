// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// What the lint pipeline carries from step to step: the input of a run, and what each step adds.
public struct LintRun: Sendable {
    /// The files or directories to check.
    public var paths: [String]
    /// Globs. A file that matches one is not checked.
    public var exclude: [String]
    /// The rule ids that are switched off.
    public var disable: [String]
    /// A warning fails the run too.
    public var strict: Bool
    /// The Swift files under paths (CollectFilesFilter).
    var files: [String] = []
    /// The files that were read (ParseFilesFilter).
    var sources: [LintSource] = []
    public internal(set) var findings: [Finding] = []
    /// The findings that a comment allowed (ApplySuppressionsFilter).
    public internal(set) var suppressed: [Finding] = []
    /// Each comment that allowed a finding.
    var usedMarkers: Set<Marker> = []
    /// Each path that could not be read: the check is not complete.
    var errors: [String] = []
    /// The text for stdout and for stderr (FormatReportFilter).
    public internal(set) var report = ""
    public internal(set) var errorReport = ""
    /// 0 for no findings, 1 for findings, 2 when a path could not be read.
    public internal(set) var exitCode: Int32 = 0

    public init(paths: [String] = [], exclude: [String] = [], disable: [String] = [], strict: Bool = false) {
        self.paths = paths
        self.exclude = exclude
        self.disable = disable
        self.strict = strict
    }
}
