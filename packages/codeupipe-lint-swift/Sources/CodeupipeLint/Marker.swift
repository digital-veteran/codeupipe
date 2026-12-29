// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A comment "cup: allow-...". It allows a finding on its line, or on the line below when it is alone.
struct Marker: Hashable, Sendable {
    let path: String
    let line: Int
    let col: Int
    let kind: String
    let alone: Bool
}
