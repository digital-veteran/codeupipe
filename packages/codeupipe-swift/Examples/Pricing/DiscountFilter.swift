// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Takes a rate off the price.
public struct DiscountFilter: Filter {
    let rate: Double

    public func call(_ payload: inout Payload) {
        let price = payload.get("price")?.number ?? 0
        payload.insert("price", (price * (1 - rate) * 100).rounded() / 100)
    }
}
