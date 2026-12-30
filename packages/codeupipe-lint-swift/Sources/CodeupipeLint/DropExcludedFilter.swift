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
        let globs = run.exclude.map { Array($0.unicodeScalars) }
        run.files.removeAll { file in globs.contains { matches(Array(file.unicodeScalars), $0) } }
    }

    /// Goes back to the last "*" only, so that a glob with many of them takes little time.
    private func matches(_ text: [Unicode.Scalar], _ glob: [Unicode.Scalar]) -> Bool {
        var (i, g) = (0, 0)
        var star: (text: Int, glob: Int)?
        while i < text.count {
            if g < glob.count && glob[g] == "*" {
                star = (i, g + 1)
                g += 1
            } else if let end = afterOne(glob, g, text[i]) {
                (i, g) = (i + 1, end)
            } else if let last = star {
                star = (last.text + 1, last.glob)
                (i, g) = (last.text + 1, last.glob)
            } else {
                return false
            }
        }
        return glob[g...].allSatisfy { $0 == "*" }
    }

    /// The index after the part of the glob that stands for the character, or nil when it does not.
    private func afterOne(_ glob: [Unicode.Scalar], _ g: Int, _ char: Unicode.Scalar) -> Int? {
        if g >= glob.count { return nil }
        let isOther = g + 1 < glob.count && glob[g + 1] == "!"
        let first = g + (isOther ? 2 : 1)
        // With no "]" the bracket is a plain character. A "]" that comes first is one of the characters.
        if glob[g] == "[", let end = glob.indices.first(where: { $0 > first && glob[$0] == "]" }) {
            return isIn(char, Array(glob[first..<end])) != isOther ? end + 1 : nil
        }
        return glob[g] == "?" || glob[g] == char ? g + 1 : nil
    }

    private func isIn(_ char: Unicode.Scalar, _ set: [Unicode.Scalar]) -> Bool {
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
