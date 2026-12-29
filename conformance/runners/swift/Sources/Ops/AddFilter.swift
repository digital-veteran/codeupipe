// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct AddFilter: Filter {
    let key: String
    let by: Double

    func call(_ payload: inout Payload) throws {
        guard let old = payload.get(key, 0).number else { throw OpError(description: "'\(key)' is not a number") }
        payload.insert(key, old + by)
    }
}
