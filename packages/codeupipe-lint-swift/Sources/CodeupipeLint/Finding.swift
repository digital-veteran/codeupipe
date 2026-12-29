// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// One finding, at a place.
public struct Finding: Sendable {
    public let path: String
    public let line: Int
    public let col: Int
    public let rule: Rule
    public let message: String
    /// The line of the `add...` call around the finding.
    let callLine: Int

    var text: String { "\(path):\(line):\(col)  \(rule.id) \(rule.slug)  \(message)" }
}
