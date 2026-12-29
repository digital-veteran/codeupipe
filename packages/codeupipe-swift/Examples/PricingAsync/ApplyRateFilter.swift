// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Takes the rate of the customer off the price.
struct ApplyRateFilter: Filter {
    func call(_ payload: inout Payload) {
        let price = payload.get("price")?.number ?? 0
        let rate = payload.get("rate")?.number ?? 0
        payload.insert("price", (price * (1 - rate) * 100).rounded() / 100)
    }
}
