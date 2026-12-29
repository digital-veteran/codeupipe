// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// The compiler cannot keep the output the same, so it writes nothing. The text names the place.
public struct Refusal: Error, CustomStringConvertible {
    public let description: String

    init(_ message: String) { description = message }

    init(_ file: SourceFile, _ token: Int, _ message: String) {
        let at = file.code.at(token)
        description = "\(file.code.path):\(at.line):\(at.col): \(message)"
    }
}
