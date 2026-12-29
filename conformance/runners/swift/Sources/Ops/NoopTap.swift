// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct NoopTap: Tap {
    func observe(_ payload: Payload) {}
}
