// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A target of a Package.swift.
struct Target: Equatable, Sendable {
    let name: String
    let isTest: Bool
    /// The directory, relative to the root.
    let path: String
}
