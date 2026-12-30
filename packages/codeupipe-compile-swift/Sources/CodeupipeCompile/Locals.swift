// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// Finds the names that code declares: "let rate", "let (key, n)", "for key in ..", "case .some(let key)", "{ key, n in", a
/// parameter, or a local function. Such a name hides the same name of the type and of the files.
///
/// It can give a name too many. The compiler then knows less of the code, and its output stays right.
struct Locals {
    private let code: Source
    private let scanner: Scanner

    init(_ code: Source) {
        self.code = code
        scanner = Scanner(code)
    }

    private func at(_ i: Int) -> Token { code.at(i) }

    /// The tokens of a range that declare a name.
    // cup: allow-plain shared by the Filters: it reads the shape of the code
    func tokens(_ range: Range<Int>) -> Set<Int> {
        var found: Set<Int> = []
        for i in range where !at(i - 1).at(".", "?.") {
            if at(i).at("let", "var") {
                binding(i, range.upperBound, &found)
            } else if at(i).at("for") {
                let end = (i..<range.upperBound).first { at($0).at("in") } ?? i
                pattern(i + 1..<max(end, i + 1), &found)
            } else if at(i).at("func") || (at(i).at("init") && at(i + 1).at("(")) {
                if at(i).at("func") { found.insert(i + 1) }
                if let open = (i..<range.upperBound).first(where: { at($0).at("(") }) { parameters(open, &found) }
            } else if at(i).at("{") {
                closure(i, &found)
            }
        }
        return found
    }

    /// The names of those tokens, and "error", which a "catch" declares.
    func names(_ range: Range<Int>) -> Set<String> {
        let implicit = range.contains { at($0).at("catch") } ? ["error"] : []
        return Set(tokens(range).map { at($0).text } + implicit)
    }

    /// "let a = 1, (b, c) = t", "case let .some(a)".
    // cup: allow-plain shared by the Filters: it reads the shape of the code
    private func binding(_ i: Int, _ limit: Int, _ found: inout Set<Int>) {
        if at(i - 1).at("case") {
            let end = (i + 1..<max(limit, i + 1)).first { at($0).at("=", "where", "in", "{") } ?? limit
            return pattern(i + 1..<end, &found)
        }
        var next = i
        repeat {
            pattern(next + 1..<code.after(next + 1), &found)
            next = scanner.afterExpression(next + 1, limit)
            // Of "if let a = b, c", the "c" is a condition.
        } while next < limit && at(next).at(",") && !at(i - 1).at("if", "guard", "while", ",")
            && !at(next + 1).at("let", "var")
    }

    /// Each name of a pattern: not the case of ".some(a)", and not the label of "(first: a)".
    // cup: allow-plain shared by the Filters: it reads the shape of the code
    private func pattern(_ range: Range<Int>, _ found: inout Set<Int>) {
        for i in range where at(i).isWord && !at(i - 1).at(".") && !at(i).at("let", "var", "case", "try", "await") {
            let isLabel = at(i + 1).at(":") && code.enclosing(i, range).map { at($0).at("(") } == true
            if !isLabel { found.insert(i) }
        }
    }

    // cup: allow-plain shared by the Filters: it reads the shape of the code
    private func parameters(_ open: Int, _ found: inout Set<Int>) {
        for part in scanner.split(open + 1..<max(code.pair(open), open + 1)) {
            if let colon = part.first(where: { at($0).at(":") }) { found.insert(colon - 1) }
        }
    }

    /// "{ a, b in", "{ [self] (a: Int, b) -> Int in".
    // cup: allow-plain shared by the Filters: it reads the shape of the code
    private func closure(_ brace: Int, _ found: inout Set<Int>) {
        var names: Set<Int> = []
        var i = brace + 1
        while at(i).at("@") { i = scanner.afterAnnotation(i) }
        if at(i).at("[") {
            names.formUnion((i..<max(code.pair(i), i)).filter { at($0 + 1).at("=", ",", "]") && at($0 - 1).at("[", ",") })
            i = code.after(i)
        }
        if at(i).at("(") {
            names.formUnion((i..<max(code.pair(i), i)).filter { at($0).isWord && at($0 + 1).at(":", ",", ")") })
        }
        let head = Array(i..<max(code.pair(brace), i)).prefix {
            !at($0).at("in", "{", "=", ";") && !at($0).at(Locals.statements)
        }
        guard let last = head.last, at(last + 1).at("in") else { return }
        names.formUnion(head.filter { at($0).isWord && at($0 + 1).at(",", "in") && ($0 == i || at($0 - 1).at(",")) })
        found.formUnion(names)
    }

    private static let statements: Set<String> = ["for", "if", "guard", "while", "let", "var", "return", "switch", "case"]
}
