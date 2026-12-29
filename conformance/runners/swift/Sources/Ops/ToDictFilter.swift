// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct ToDictFilter: Filter {
    let to: String

    func call(_ payload: inout Payload) {
        payload.insert(to, payload.toDict())
    }
}
