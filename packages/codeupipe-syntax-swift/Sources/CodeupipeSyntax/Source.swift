// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A file, as tokens. The last token is of the kind `end`. A part of it is a range of the indexes of its tokens.
public struct Source: Sendable {
    public let path: String
    public let tokens: [Token]
    public let comments: [Comment]
    let scalars: [Unicode.Scalar]
    let pairs: [Int: Int]

    public func at(_ index: Int) -> Token { tokens.indices.contains(index) ? tokens[index] : tokens[tokens.count - 1] }

    /// The index of the token that closes the bracket, or the string with values, at an index; and the other way round.
    public func pair(_ index: Int) -> Int { pairs[index] ?? index }

    /// The index after a token, or after the bracket or the string that starts there.
    public func after(_ index: Int) -> Int { max(pairs[index] ?? index, index) + 1 }

    /// There is a new line before the token.
    public func startsLine(_ index: Int) -> Bool { index == 0 || at(index).line > at(index - 1).lastLine }

    /// There is white space, or a comment, before the token.
    public func hasSpaceBefore(_ index: Int) -> Bool { index == 0 || at(index).offset > at(index - 1).end }

    /// The code from an offset to another.
    public func text(_ from: Int, _ to: Int) -> String {
        var out = String.UnicodeScalarView()
        out.append(contentsOf: scalars[from..<to])
        return String(out)
    }

    /// The code of a range, as it is in the file.
    public func code(_ range: Range<Int>) -> String {
        range.isEmpty ? "" : text(at(range.lowerBound).offset, at(range.upperBound - 1).end)
    }

    /// The code of a range in one line, with each run of white space made to one space.
    public func line(_ range: Range<Int>) -> String {
        range.map { ($0 > range.lowerBound && hasSpaceBefore($0) ? " " : "") + at($0).text }.joined()
    }

    /// The indexes of a range that are not inside of a bracket.
    public func outside(_ range: Range<Int>) -> [Int] {
        var found: [Int] = []
        var i = range.lowerBound
        while i < range.upperBound {
            found.append(i)
            i = after(i)
        }
        return found
    }

    /// The index of the bracket around a token, in a range.
    public func enclosing(_ token: Int, _ range: Range<Int>) -> Int? {
        var i = token - 1
        while i >= range.lowerBound {
            if let other = pairs[i] {
                if other > i { return i }
                i = other
            }
            i -= 1
        }
        return nil
    }
}
