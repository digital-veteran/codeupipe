// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Prints the order. It cannot change it.
public struct AuditTap: Tap {
    public init() {}

    public func observe(_ payload: Payload) {
        print("audit: \(Value(payload.toDict()))")
    }
}
