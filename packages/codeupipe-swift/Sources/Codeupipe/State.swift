// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// An error that ``State`` keeps: the label of the step that failed, and the error.
public struct StepFailure: Sendable {
    public let label: String
    public let error: any Error
}

/// State records what happened in one run: the steps that executed, the steps that a Valve skipped, the errors, and the
/// time of each step when timing is on.
///
/// Give one to a run, or read that of the run that started last with ``PipelineOf/state``. A failed run keeps the steps
/// that completed before the failure.
public struct State: Sendable {
    public internal(set) var executed: [String] = []
    public internal(set) var skipped: [String] = []
    public internal(set) var errors: [StepFailure] = []

    /// The time of each step, by label, when timing is on.
    public internal(set) var timings: [String: Duration] = [:]

    public init() {}
}
