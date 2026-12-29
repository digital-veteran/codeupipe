// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Marks the order as a bulk order.
public struct MarkBulkFilter: Filter {
    public func call(_ payload: inout Payload) {
        payload.insert("bulk", true)
    }
}
