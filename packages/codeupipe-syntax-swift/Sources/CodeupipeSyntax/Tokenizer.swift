// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
/// Reads the text of a Swift file as tokens. Of an `#if` with an `#else`, it reads the first branch.
public struct Tokenizer {
    private let text: [Unicode.Scalar]
    private var tokens: [Token] = []
    private var pairs: [Int: Int] = [:]
    private var comments: [Comment] = []
    private var open: [Int] = []
    private var at = 0
    private var line = 1
    private var lineStart = 0

    public static func read(_ path: String, _ text: String) throws -> Source {
        var tokenizer = Tokenizer(text)
        try tokenizer.readAll()
        return Source(
            path: path, tokens: tokenizer.tokens, comments: tokenizer.comments, scalars: tokenizer.text,
            pairs: tokenizer.pairs)
    }

    private init(_ text: String) {
        // The three kinds of line end are one.
        var scalars: [Unicode.Scalar] = []
        for scalar in text.unicodeScalars where scalar != "\n" || scalars.last != "\r" { scalars.append(scalar) }
        // A file can start with the mark of its encoding.
        if scalars.first == "\u{FEFF}" { scalars.removeFirst() }
        self.text = scalars.map { $0 == "\r" ? "\n" : $0 }
    }

    private func char(_ index: Int) -> Unicode.Scalar { index < text.count ? text[index] : "\0" }

    private func starts(_ wanted: String, _ index: Int) -> Bool {
        var i = index
        for scalar in wanted.unicodeScalars {
            guard i < text.count, text[i] == scalar else { return false }
            i += 1
        }
        return true
    }

    private mutating func readAll() throws {
        if starts("#!", 0) { move(to: lineEnd()) }
        while at < text.count { try next() }
        if let last = open.last { throw fail("'\(tokens[last].text)' is not closed", tokens[last]) }
        add(.end, at)
    }

    private mutating func next() throws {
        let c = text[at]
        if c == "\n" || c.properties.isWhitespace {
            move(to: at + 1)
        } else if starts("//", at) {
            comment(lineEnd())
        } else if starts("/*", at) {
            comment(try blockEnd())
        } else if c == "\"" || (c == "#" && isRaw("\"")) {
            try string()
        } else if c == "/" || (c == "#" && isRaw("/")), let end = regexEnd() {
            add(.regex, end)
        } else if c == "`" {
            guard let end = (at + 1..<text.count).first(where: { text[$0] == "`" }) else {
                throw failHere("a name in backticks is not closed")
            }
            add(.word, end + 1)
        } else if c == "#" {
            directive()
        } else if isDigit(c) {
            add(.number, numberEnd())
        } else if isName(c) {
            word()
        } else {
            try symbol()
        }
    }

    private func isDigit(_ c: Unicode.Scalar) -> Bool { c >= "0" && c <= "9" }

    private func isName(_ c: Unicode.Scalar) -> Bool {
        c == "_" || c == "$" || isDigit(c) || c.properties.isAlphabetic || c.value > 0x2000
    }

    private mutating func move(to end: Int) {
        while at < end {
            at += 1
            if text[at - 1] == "\n" {
                line += 1
                lineStart = at
            }
        }
    }

    private func fail(_ message: String, _ token: Token) -> SyntaxError {
        SyntaxError(message: message, line: token.line, col: token.col)
    }

    private func failHere(_ message: String) -> SyntaxError {
        SyntaxError(message: message, line: line, col: at - lineStart + 1)
    }

    @discardableResult
    private mutating func add(_ kind: Kind, _ end: Int) -> Int {
        let (from, first, col) = (at, line, at - lineStart + 1)
        move(to: end)
        var code = String.UnicodeScalarView()
        code.append(contentsOf: text[from..<end])
        tokens.append(Token(kind: kind, text: String(code), offset: from, end: end, line: first, col: col, lastLine: line))
        return tokens.count - 1
    }

    private func lineEnd() -> Int {
        var end = at
        while end < text.count && text[end] != "\n" { end += 1 }
        return end
    }

    /// A comment can have a comment in it.
    private func blockEnd() throws -> Int {
        var (depth, i) = (0, at)
        while i < text.count {
            if starts("/*", i) {
                depth += 1
                i += 2
            } else if starts("*/", i) {
                depth -= 1
                i += 2
                if depth == 0 { return i }
            } else {
                i += 1
            }
        }
        throw failHere("a comment is not closed")
    }

    private mutating func comment(_ end: Int) {
        let alone = text[lineStart..<at].allSatisfy(\.properties.isWhitespace)
        var code = String.UnicodeScalarView()
        code.append(contentsOf: text[at..<end])
        comments.append(Comment(text: String(code), line: line, col: at - lineStart + 1, alone: alone))
        move(to: end)
    }

    private func wordEnd(_ from: Int) -> Int {
        var end = from
        while end < text.count && isName(text[end]) { end += 1 }
        return end
    }

    private mutating func word() {
        let end = wordEnd(at)
        // "as?" and "try!" are one word. "as ? b : c" is not.
        let marked =
            (starts("as", at) && end - at == 2 || starts("try", at) && end - at == 3)
            && (char(end) == "?" || char(end) == "!")
        add(.word, marked ? end + 1 : end)
    }

    /// "#if" and its branches, or a word such as "#selector".
    private mutating func directive() {
        let end = wordEnd(at + 1)
        let name = Source(path: "", tokens: [], comments: [], scalars: text, pairs: [:]).text(at, end)
        switch name {
        case "#if", "#endif", "#sourceLocation": move(to: lineEnd())
        case "#else", "#elseif":
            var depth = 1
            while at < text.count && depth > 0 {
                move(to: min(lineEnd() + 1, text.count))
                var i = at
                while i < text.count && text[i] != "\n" && text[i].properties.isWhitespace { i += 1 }
                if starts("#if", i) { depth += 1 }
                if starts("#endif", i) { depth -= 1 }
            }
            move(to: lineEnd())
        default: add(end == at + 1 ? .symbol : .word, end)
        }
    }

    private func numberEnd() -> Int {
        var end = wordEnd(at)
        if char(end) == "." && isDigit(char(end + 1)) { end = wordEnd(end + 1) }
        let isHexadecimal = starts("0x", at)
        let last = text[end - 1]
        let isExponent = isHexadecimal ? last == "p" || last == "P" : last == "e" || last == "E"
        return isExponent && (char(end) == "+" || char(end) == "-") ? wordEnd(end + 1) : end
    }

    // #"..."# and #/.../#
    private func isRaw(_ mark: Unicode.Scalar) -> Bool {
        var i = at
        while char(i) == "#" { i += 1 }
        return char(i) == mark
    }

    /// The end of a regex literal that starts here, or nil when the "/" is an operator.
    private func regexEnd() -> Int? {
        var i = at
        while char(i) == "#" { i += 1 }
        let hashes = String(repeating: "#", count: i - at)
        if hashes.isEmpty {
            let before = tokens.last
            let isValue =
                before.map { $0.kind != .symbol && !$0.at(Tokenizer.beforeValue) || $0.at(")", "]", "}", "!", "?") } ?? false
            // "(/)" gives the operator to a function.
            if isValue || char(i + 1).properties.isWhitespace || char(i + 1) == "=" || char(i + 1) == ")" { return nil }
        }
        i += 1
        while i < text.count && (text[i] != "\n" || !hashes.isEmpty) {
            if text[i] == "\\" {
                i += 2
            } else if starts("/" + hashes, i) {
                return hashes.isEmpty && text[i - 1].properties.isWhitespace ? nil : i + 1 + hashes.count
            } else {
                i += 1
            }
        }
        return nil
    }

    private static let beforeValue: Set<String> = [
        "return", "in", "case", "try", "try?", "try!", "await", "throw", "if", "while",
    ]

    /// A string with no value in it is one token. With values, it is its pieces, and the code between them.
    private mutating func string() throws {
        let started = failHere("a string is not closed")
        let first = tokens.count
        var end = at
        while char(end) == "#" { end += 1 }
        let hashes = String(repeating: "#", count: end - at)
        let isLong = starts("\"\"\"", end) && !isShort(end, hashes)
        let mark = (isLong ? "\"\"\"" : "\"") + hashes
        end += isLong ? 3 : 1
        while !starts(mark, end) {
            if end >= text.count || (!isLong && text[end] == "\n") { throw started }
            if starts("\\" + hashes + "(", end) {
                add(.template, end)
                if open.count >= 500 { throw failHere("too many brackets") }
                open.append(add(.symbol, end + 2 + hashes.count))
                let depth = open.count
                while open.count >= depth {
                    if at >= text.count { throw fail("'\\(' is not closed", tokens[open[depth - 1]]) }
                    try next()
                }
                end = at
            } else {
                end += starts("\\" + hashes, end) ? 2 + hashes.count : 1
            }
        }
        end += mark.unicodeScalars.count
        if tokens.count == first {
            add(.string, end)
        } else {
            let last = add(.template, end)
            pairs[first] = last
            pairs[last] = first
        }
    }

    /// #"""# has one quote in it. It is not the start of a string of more than one line.
    private func isShort(_ quotes: Int, _ hashes: String) -> Bool {
        if hashes.isEmpty { return false }
        var i = quotes + 2
        while i < text.count && text[i] != "\n" {
            if starts("\"" + hashes, i) { return true }
            i += 1
        }
        return false
    }

    private mutating func symbol() throws {
        let name = Tokenizer.symbols.first { starts($0, at) }
        let index = add(.symbol, at + (name?.unicodeScalars.count ?? 1))
        let text = tokens[index].text
        if ["(", "[", "{"].contains(text) {
            if open.count >= 500 { throw fail("too many brackets", tokens[index]) }
            open.append(index)
        } else if [")", "]", "}"].contains(text) {
            guard let first = open.popLast() else { throw fail("'\(text)' closes nothing", tokens[index]) }
            let wanted = ["[": "]", "{": "}"][tokens[first].text] ?? ")"
            if text != wanted { throw fail("'\(text)' is in the place of '\(wanted)'", tokens[index]) }
            pairs[first] = index
            pairs[index] = first
        }
    }

    private static let symbols = [
        "===", "!==", "...", "..<", "->", "==", "!=", "<=", ">=", "&&", "||", "??", "?.", "+=", "-=", "*=", "/=", "%=", "&+",
        "&-",
        "&*", "~=", "<<",
    ]
}
