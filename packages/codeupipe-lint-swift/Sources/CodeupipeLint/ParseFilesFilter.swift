// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax
import Foundation

/// Reads each file: its tokens, its declarations and its markers. A file with a syntax error is a finding, CUP-I000.
///
/// Reads files. Writes sources, findings, and errors for a file that cannot be read.
struct ParseFilesFilter: FilterOf {
    func call(_ run: inout LintRun) {
        for path in run.files {
            guard let text = try? String(contentsOfFile: path, encoding: .utf8) else {
                run.errors.append("\(path): cannot be read")
                continue
            }
            do {
                let code = try Tokenizer.read(path, text)
                run.sources.append(LintSource(code: code, file: Scanner(code).file(), markers: markers(code)))
            } catch let error as SyntaxError {
                run.findings.append(
                    Rule.I000.finding(path, error.line, error.col, "The file does not parse: \(error.message)"))
            } catch {
                run.errors.append("\(path): \(error)")
            }
        }
    }

    /// Each line of a comment that starts with "cup: allow-...". Text in a string is not a comment.
    private func markers(_ code: Source) -> [Marker] {
        code.comments.flatMap { comment in
            comment.text.split(separator: "\n", omittingEmptySubsequences: false).enumerated().compactMap { i, line in
                let start = line.drop { " \t/*".contains($0) }
                guard start.hasPrefix("cup:") else { return nil }
                let kind = start.dropFirst(4).drop { $0 == " " || $0 == "\t" }
                guard kind.hasPrefix("allow-") else { return nil }
                return Marker(
                    path: code.path, line: comment.line + i, col: line.count - start.count + (i == 0 ? comment.col : 1),
                    kind: String(kind.prefix { $0 == "-" || $0.isASCII && ($0.isLetter || $0.isNumber) }),
                    alone: i > 0 || comment.alone)
            }
        }
    }
}
