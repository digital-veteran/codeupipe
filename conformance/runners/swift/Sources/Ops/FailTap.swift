// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct FailTap: Tap {
    let message: String

    func observe(_ payload: Payload) throws {
        throw OpError(description: message)
    }
}
