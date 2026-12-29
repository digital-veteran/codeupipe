// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Drops the files that match a glob of exclude (cup.config.json and --exclude).
///
/// A glob follows Python's fnmatch, as in the other linters. "*" is any text, a "/" too. "?" is one character. "[abc]" is one
/// of the characters, "[a-z]" is a range, and "[!a]" is any character but those.
///
/// Reads exclude and files. Writes files.
struct DropExcludedFilter: FilterOf {
    func call(_ run: inout LintRun) {
        let globs = run.exclude.map { Array($0) }
        run.files.removeAll { file in globs.contains { matches(Array(file)[...], $0[...]) } }
    }

    private func matches(_ text: ArraySlice<Character>, _ glob: ArraySlice<Character>) -> Bool {
        guard let first = glob.first else { return text.isEmpty }
        let rest = glob.dropFirst()
        if first == "*" { return matches(text, rest) || (!text.isEmpty && matches(text.dropFirst(), glob)) }
        guard let char = text.first else { return false }
        // With no "]" the bracket is a plain character. A "]" that comes first is one of the characters.
        if first == "[", let end = rest.dropFirst(rest.first == "!" ? 2 : 1).firstIndex(of: "]") {
            let isOther = rest.first == "!"
            let found = isIn(char, Array(rest[rest.startIndex..<end].dropFirst(isOther ? 1 : 0)))
            return found != isOther && matches(text.dropFirst(), glob[(end + 1)...])
        }
        return (first == "?" || first == char) && matches(text.dropFirst(), rest)
    }

    private func isIn(_ char: Character, _ set: [Character]) -> Bool {
        var i = 0
        while i < set.count {
            if i + 2 < set.count && set[i + 1] == "-" {
                if set[i] <= char && char <= set[i + 2] { return true }
                i += 3
            } else {
                if set[i] == char { return true }
                i += 1
            }
        }
        return false
    }
}
