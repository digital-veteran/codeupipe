import Codeupipe

struct NoopTap: Tap {
    func observe(_ payload: Payload) {}
}
