// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Writes into a copy, and keeps the copy as a map.
struct ForkFilter: Filter {
    let key: String
    let value: Value
    let to: String

    func call(_ payload: inout Payload) {
        var fork = payload.copy()
        fork.insert(key, value)
        payload.insert(to, fork.toDict())
    }
}
