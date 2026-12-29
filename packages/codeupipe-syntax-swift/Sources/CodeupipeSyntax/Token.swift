// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// What a token is. A template is a piece of the text of a string that has a value in it: `"a \(b) c"`.
public enum Kind: Sendable { case word, number, string, template, regex, symbol, end }

/// A token of Swift, at a place in its file. An offset counts the Unicode scalars before it.
public struct Token: Sendable {
    public let kind: Kind
    public let text: String
    public let offset: Int
    public let end: Int
    public let line: Int
    public let col: Int
    /// The line of its last character: a string can have more than one line.
    public let lastLine: Int

    public func at(_ wanted: String...) -> Bool { isCode && wanted.contains(text) }

    public func at(_ wanted: Set<String>) -> Bool { isCode && wanted.contains(text) }

    private var isCode: Bool { kind != .string && kind != .template && kind != .regex }

    public var isWord: Bool { kind == .word }
}

public struct Comment: Sendable {
    public let text: String
    public let line: Int
    public let col: Int
    /// There is no code before the comment on its line.
    public let alone: Bool
}

/// A string, a comment or a bracket has no end.
public struct SyntaxError: Error, Sendable {
    public let message: String
    public let line: Int
    public let col: Int
}
