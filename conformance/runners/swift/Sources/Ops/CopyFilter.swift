// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct CopyFilter: Filter {
    let from: String
    let to: String

    func call(_ payload: inout Payload) {
        payload.insert(to, payload.get(from))
    }
}
