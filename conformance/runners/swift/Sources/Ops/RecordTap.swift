// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct RecordTap: Tap {
    let sink: Sink
    let key: String

    func observe(_ payload: Payload) {
        sink.taps.append(payload.get(key, .null))
    }
}
