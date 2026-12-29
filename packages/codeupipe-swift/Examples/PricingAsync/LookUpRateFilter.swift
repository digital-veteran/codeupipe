// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Asks the rate service for the rate of the customer, and waits for it.
struct LookUpRateFilter: AsyncFilter {
    func call(_ payload: inout Payload) async throws {
        payload.insert("rate", try await RateService.rate(for: payload.get("tier")?.string ?? ""))
    }
}
