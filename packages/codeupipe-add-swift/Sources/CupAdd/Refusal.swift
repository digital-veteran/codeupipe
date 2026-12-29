// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// The command cannot do what it was asked, and writes nothing. The exit code is 1 when a file exists, and 2 when the
/// arguments cannot be used (conformance/ADD.md).
public struct Refusal: Error {
    public let message: String
    public let exitCode: Int32

    init(_ message: String, exitCode: Int32 = 2) {
        self.message = message
        self.exitCode = exitCode
    }
}
