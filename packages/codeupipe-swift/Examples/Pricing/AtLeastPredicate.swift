// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Is the number at the key as large as the minimum?
public struct AtLeastPredicate: Predicate {
    let key: String
    let minimum: Double

    public func test(_ payload: Payload) -> Bool {
        (payload.get(key)?.number ?? 0) >= minimum
    }
}
