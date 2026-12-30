// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// A part of a file, with some of its tokens changed.
struct Rewrite {
    private struct Edit {
        let from: Int
        let to: Int
        let text: String
        let order: Int
    }

    private let file: SourceFile
    private var code: Source { file.code }
    private let all: Range<Int>
    private var edits: [Edit] = []
    private var changed: Set<Int> = []

    init(_ file: SourceFile, _ all: Range<Int>) {
        self.file = file
        self.all = all
    }

    func has(_ token: Int) -> Bool { changed.contains(token) }

    /// The tokens of range become text.
    // cup: allow-plain part of LowerStepsFilter: the changed text
    mutating func put(_ range: Range<Int>, _ text: String) {
        if range.isEmpty { return }
        add(code.at(range.lowerBound).offset, code.at(range.upperBound - 1).end, text)
        changed.formUnion(range)
    }

    /// The tokens of range go away, with the space after them, and text comes in their place.
    mutating func putUpTo(_ range: Range<Int>, _ text: String) {
        add(code.at(range.lowerBound).offset, code.at(range.upperBound).offset, text)
        changed.formUnion(range)
    }

    /// The tokens of range go away, with the space before them, and text comes in their place.
    mutating func putBehind(_ range: Range<Int>, _ text: String) {
        add(code.at(range.lowerBound - 1).end, code.at(range.upperBound - 1).end, text)
        changed.formUnion(range)
    }

    mutating func before(_ token: Int, _ text: String) { add(code.at(token).offset, code.at(token).offset, text) }

    mutating func behind(_ token: Int, _ text: String) { add(code.at(token).end, code.at(token).end, text) }

    private mutating func add(_ from: Int, _ to: Int, _ text: String) {
        edits.append(Edit(from: from, to: to, text: text, order: edits.count))
    }

    // cup: allow-plain part of LowerStepsFilter: the changed text
    func text() throws -> String {
        var out = ""
        var offset = code.at(all.lowerBound).offset
        for edit in edits.sorted(by: { ($0.from, $0.to, $0.order) < ($1.from, $1.to, $1.order) }) {
            if edit.from < offset { throw Refusal(file, all.lowerBound, "this code cannot be read. Does it build?") }
            out += code.text(offset, edit.from) + edit.text
            offset = edit.to
        }
        return out + code.text(offset, code.at(all.upperBound - 1).end)
    }
}
