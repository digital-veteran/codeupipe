// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct RecordHook: Hook {
    let sink: Sink

    func before(_ step: String, _ payload: Payload) {
        sink.events.append(("before", step))
    }

    func after(_ step: String, _ payload: Payload) {
        sink.events.append(("after", step))
    }

    func onError(_ step: String, _ error: any Error, _ payload: Payload) {
        sink.events.append(("error", step))
    }
}
