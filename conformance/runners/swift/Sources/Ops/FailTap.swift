import Codeupipe

struct FailTap: Tap {
    let message: String

    func observe(_ payload: Payload) throws {
        throw OpError(description: message)
    }
}
