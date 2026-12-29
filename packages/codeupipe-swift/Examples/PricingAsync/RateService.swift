// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// In the place of a service on the network: it answers after a short time.
enum RateService {
    // cup: allow-plain in the place of a service on the network
    static func rate(for tier: String) async throws -> Double {
        try await Task.sleep(nanoseconds: 5_000_000)
        return tier == "gold" ? 0.2 : 0.1
    }
}
