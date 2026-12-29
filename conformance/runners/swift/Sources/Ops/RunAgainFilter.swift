// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Runs the pipeline of the case again, once: the inner run does not run it a third time.
struct RunAgainFilter: Filter {
    let sink: Sink
    let input: Payload

    func call(_ payload: inout Payload) throws {
        if payload.get("inner") != true { try sink.runAgainNow(input) }
    }
}
