// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax
import Foundation

/// An "#if" of a file, up to its "#endif", as offsets. The tokens of a file have only its first branch.
struct Condition: Sendable {
    let from: Int
    var to = Int.max
    var hasElse = false

    // cup: allow-plain part of ReadSourcesFilter: it reads the shape of a file
    static func all(_ code: Source) -> [Condition] {
        var found: [Condition] = []
        var open: [Int] = []
        for i in code.tokens.indices {
            let start = i == 0 ? 0 : code.at(i - 1).end
            let between = code.text(start, code.at(i).offset)
            if !between.contains("#") { continue }
            // What an "#else" holds is not in the tokens, so it is all here.
            var skipped = 0
            for line in between.split(whereSeparator: \.isNewline).map({ $0.trimmingCharacters(in: .whitespaces) }) {
                if line.hasPrefix("#if") {
                    if skipped > 0 {
                        skipped += 1
                    } else {
                        open.append(found.count)
                        found.append(Condition(from: start))
                    }
                } else if line.hasPrefix("#else"), skipped == 0, let last = open.last {
                    found[last].hasElse = true
                    skipped = 1
                } else if line.hasPrefix("#endif") {
                    skipped = max(0, skipped - 1)
                    if skipped == 0, let last = open.popLast() { found[last].to = code.at(i).offset }
                }
            }
        }
        return found
    }
}
