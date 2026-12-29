// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// `run` was called for a pipeline that has a step or a Hook that waits.
public struct AsyncStepInSyncRun: Error, CustomStringConvertible {
    public let label: String

    public var description: String { "run cannot run async step \(label). Use runAsync" }
}
