// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct AppendFilter: Filter {
    let key: String
    let value: Value

    func call(_ payload: inout Payload) {
        payload.insert(key, (payload.get(key)?.list ?? []) + [value])
    }
}
