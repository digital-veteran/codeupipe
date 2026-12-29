// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct SetFilter: Filter {
    let key: String
    let value: Value

    func call(_ payload: inout Payload) {
        payload.insert(key, value)
    }
}
