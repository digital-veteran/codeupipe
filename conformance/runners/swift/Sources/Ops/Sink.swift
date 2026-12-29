// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// What the steps of one case leave outside of the payload. One case runs at a time.
final class Sink: @unchecked Sendable {
    var taps: [Value] = []
    var events: [(kind: String, step: String)] = []
    var innerStates: [State] = []

    /// Runs the pipeline of the case again.
    var runAgain: @Sendable (Payload) async throws -> Void = { _ in }
    var runAgainNow: @Sendable (Payload) throws -> Void = { _ in }
}
