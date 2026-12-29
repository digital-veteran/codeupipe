// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// RunAgainFilter for a pipeline that waits.
struct AwaitedRunAgainFilter: AsyncFilter {
    let sink: Sink
    let input: Payload

    func call(_ payload: inout Payload) async throws {
        if payload.get("inner") != true { try await sink.runAgain(input) }
    }
}
