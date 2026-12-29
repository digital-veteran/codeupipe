// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct FailFilter: Filter {
    let message: String

    func call(_ payload: inout Payload) throws {
        throw OpError(description: message)
    }
}
