// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct RemoveFilter: Filter {
    let key: String

    func call(_ payload: inout Payload) {
        payload.remove(key)
    }
}
