// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
/// Finds the declarations of a file in its tokens.
///
/// It is not the parser of Swift: it knows the shape of a declaration and where an expression ends, and leaves the code
/// inside to its caller.
public struct Scanner {
    private let source: Source

    public init(_ source: Source) { self.source = source }

    private func at(_ index: Int) -> Token { source.at(index) }

    public func file() -> Declarations {
        var found = Declarations()
        found.members = scan(0..<source.tokens.count - 1, &found.imports)
        return found
    }

    /// The types that are declared in the code of a function, not those inside of them.
    public func typesIn(_ range: Range<Int>) -> [TypeDeclaration] {
        var found: [TypeDeclaration] = []
        var i = range.lowerBound
        while i < range.upperBound {
            if at(i).at("class", "struct", "enum", "actor") && at(i + 1).isWord && !at(i - 1).at(".", "?.") {
                let type = type(i, i, [], range.upperBound)
                found.append(type)
                i = max(type.all.upperBound, i + 1)
            } else {
                i += 1
            }
        }
        return found
    }

    /// The parts of a range between its commas. Commas inside of brackets do not count.
    public func split(_ range: Range<Int>) -> [Range<Int>] {
        var parts: [Range<Int>] = []
        var (start, i) = (range.lowerBound, range.lowerBound)
        while i < range.upperBound {
            if at(i).at(",") {
                parts.append(start..<i)
                i += 1
                start = i
            } else {
                i = max(afterArguments(i), source.after(i))
            }
        }
        if start < range.upperBound { parts.append(start..<range.upperBound) }
        return parts
    }

    /// The same as afterAngles, in an expression: "a < b, c > d" compares two times.
    private func afterArguments(_ from: Int) -> Int {
        let end = afterAngles(from)
        let isTypes = at(end).at("(", ")", "[", "]", "{", "}", ":", ";", ",", ".", "?.", "?", "!") || at(end).kind == .end
        return isTypes || source.startsLine(end) ? end : from
    }

    /// The index after the type arguments that start at "<", or the same index when they are not type arguments.
    public func afterAngles(_ from: Int) -> Int {
        guard at(from).at("<") else { return from }
        var (depth, i) = (0, from)
        while true {
            let token = at(i)
            if token.at("<") {
                depth += 1
            } else if token.at(">") {
                depth -= 1
                if depth == 0 { return i + 1 }
            } else if token.at("(", "[") {
                i = source.pair(i)
            } else if !(token.isWord || token.kind == .number
                || token.at(".", ",", "?", "??", "!", "&", ":", "->", "@", "==", "?.", "..."))
            {
                return from
            }
            i += 1
        }
    }

    /// The index after the expression, or the statement, that starts at from. A new line ends it, unless the code goes on.
    public func afterExpression(_ from: Int, _ limit: Int) -> Int {
        var i = from
        while i < limit {
            if at(i).at(";", ",", ")", "]", "}") { return i }
            if i > from && source.startsLine(i) && !goesOn(i) { return i }
            i = source.after(i)
        }
        return limit
    }

    /// The line before does not end here, or the line that starts here is a part of it.
    private func goesOn(_ i: Int) -> Bool {
        let (before, next) = (at(i - 1), at(i))
        if next.at(".", "?.", "as", "as?", "as!", "is", "?", ":", "=", "->", "else", "catch") { return true }
        // "+ b" goes on, and "-b" is a line of its own.
        if next.kind == .symbol && !next.at("(", "[", "{", "@", "&", "\\", "!") && source.hasSpaceBefore(i + 1) {
            return true
        }
        if before.kind == .symbol {
            // "a!" ends, and "a +" does not.
            if before.at(">") { return source.hasSpaceBefore(i - 1) }  // "a >", and not "Set<Int>"
            return !before.at(")", "]", "}") && !(before.at("!", "?", "...") && !source.hasSpaceBefore(i - 1))
        }
        return before.at(["in", "is", "as", "as?", "as!", "try", "try?", "try!", "await", "throw", "return", "else"])
    }

    /// The index after "@Name(..)".
    public func afterAnnotation(_ from: Int) -> Int {
        var i = from + 2
        while at(i).at(".") { i += 2 }
        return at(i).at("(") && !source.hasSpaceBefore(i) ? source.after(i) : i
    }

    /// The index after a type: "[String: Value]", "(Payload) throws -> Void", "any Error", "Order?".
    public func afterType(_ from: Int, _ limit: Int) -> Int {
        var i = from
        // Where the type starts, after "@unchecked" too.
        var start = from
        while i < limit {
            let isNext =
                i == start
                || at(i - 1).at(".", "->", "&", "any", "some", "inout", "sending", "borrowing", "consuming", "throws")
            if at(i).at("@") {
                i = afterAnnotation(i)
                start = i
            } else if at(i).at("<") {
                i = max(afterAngles(i), i + 1)
            } else if at(i).at("(", "[") {
                guard isNext || at(i - 1).at(")") else { return i }
                i = source.after(i)
            } else if at(i).at(".", "?.", "->", "&", "??") || (at(i).at("?", "!") && !source.hasSpaceBefore(i))
                || at(i).at("throws", "async")
            {
                // "-> Int async" does not exist, so these are of a function type.
                if at(i).at("throws", "async") && !at(i - 1).at(")", "async") { return i }
                i += 1
            } else if at(i).isWord
                && (isNext || at(i - 1).at("?."))
            {
                i += 1
            } else {
                return i
            }
        }
        return i
    }

    private func scan(_ range: Range<Int>, _ imports: inout [String]) -> Members {
        var members = Members()
        var i = range.lowerBound
        while i < range.upperBound {
            let start = i
            var modifiers: [String] = []
            while true {
                if at(i).at("@") {
                    i = afterAnnotation(i)
                } else if isModifier(i) {
                    modifiers.append(at(i).text)
                    i += 1
                    if at(i).at("(") && !at(i - 1).at("init") { i = source.after(i) }  // private(set)
                } else {
                    break
                }
            }
            i = max(declaration(start, i, modifiers, range.upperBound, &members, &imports), start + 1)
        }
        return members
    }

    private func isModifier(_ i: Int) -> Bool {
        if at(i).at("class") { return at(i + 1).at("func", "var", "let", "subscript") || at(i + 1).at(Scanner.modifiers) }
        if at(i + 1).at("(") { return at(i).at(Scanner.modifiers) && at(i + 2).at("set", "safe", "unsafe", "nonsending") }
        return at(i).at(Scanner.modifiers) && (at(i + 1).isWord || at(i + 1).at("@"))
    }

    private func declaration(
        _ start: Int, _ i: Int, _ modifiers: [String], _ limit: Int, _ members: inout Members, _ imports: inout [String]
    ) -> Int {
        let token = at(i)
        if token.at("import") {
            let end = afterExpression(i, limit)
            imports.append(source.code(start..<end))
            return end
        }
        if token.at("struct", "class", "enum", "protocol", "actor", "extension") && at(i + 1).isWord {
            let type = type(start, i, modifiers, limit)
            if token.at("extension") { members.extensions.append(type) } else { members.types.append(type) }
            return type.all.upperBound
        }
        if token.at("func") || (token.at("init") && (at(i + 1).at("(", "<", "?", "!"))) {
            let function = function(start, i, modifiers, limit)
            if token.at("init") { members.initializers.append(function) } else { members.functions.append(function) }
            return function.all.upperBound
        }
        if token.at("let", "var") {
            let found = variables(start, i, modifiers, limit)
            members.variables += found
            return found.last?.all.upperBound ?? i + 1
        }
        if token.at("typealias", "associatedtype") {
            let end = afterExpression(i, limit)
            members.aliases.append(Alias(name: at(i + 1).text, all: start..<end))
            return end
        }
        if token.at(";") { return i + 1 }
        if token.at("operator") {
            // "infix operator **" ends with its line, and not with the "**".
            var end = i + 1
            while end < limit && !source.startsLine(end) { end += 1 }
            members.other.append(start..<end)
            return end
        }
        var end = afterExpression(i, limit)
        // "deinit {", "subscript(..) -> T {", "if a {" and "} else {" are one statement.
        while at(end).at("else", "catch") { end = afterExpression(end, limit) }
        end = max(end, i + 1)
        members.other.append(start..<end)
        return end
    }

    private func parameters(_ open: Int) -> [Parameter] {
        split(open + 1..<source.pair(open)).compactMap { part in
            var i = part.lowerBound
            while at(i).at("@") { i = afterAnnotation(i) }
            guard let colon = part.first(where: { $0 > i && at($0).at(":") }) else { return nil }
            let equals = source.outside(colon..<part.upperBound).first { at($0).at("=") } ?? part.upperBound
            return Parameter(
                label: at(i).text, name: at(colon - 1).text, nameAt: colon - 1, type: colon + 1..<equals,
                value: min(equals + 1, part.upperBound)..<part.upperBound)
        }
    }

    private func function(_ start: Int, _ keyword: Int, _ modifiers: [String], _ limit: Int) -> Function {
        let nameAt = at(keyword).at("init") ? keyword : keyword + 1
        // The name of an operator can be more than one token: "func +++ (..)".
        var i = nameAt + 1
        while i < limit && !at(i).at("(", "<") { i += 1 }
        let isGeneric = at(i).at("<")
        if isGeneric { i = max(afterAngles(i), i + 1) }
        guard at(i).at("(") else {
            return Function(
                name: at(nameAt).text, nameAt: nameAt, all: start..<limit, modifiers: modifiers, isGeneric: isGeneric,
                parameters: [], effects: [], result: limit..<limit, body: nil)
        }
        let parameters = parameters(i)
        i = source.after(i)
        var effects: [String] = []
        while at(i).at("async", "throws", "rethrows", "reasync") {
            effects.append(at(i).text)
            i += 1
            if at(i).at("(") { i = source.after(i) }  // throws(Failure)
        }
        var result = i..<i
        if at(i).at("->") {
            result = i + 1..<afterType(i + 1, limit)
            i = result.upperBound
        }
        if at(i).at("where") {
            // One of a protocol has no body: it ends with its line, unless its list goes on.
            i += 1
            while i < limit && !at(i).at("{") && (!source.startsLine(i) || at(i - 1).at(",", "&", ":", "==", "where")) {
                i += 1
            }
        }
        var body: Range<Int>?
        if at(i).at("{") {
            body = i + 1..<source.pair(i)
            i = source.after(i)
        }
        return Function(
            name: at(nameAt).text, nameAt: nameAt, all: start..<i, modifiers: modifiers, isGeneric: isGeneric,
            parameters: parameters, effects: effects, result: result, body: body)
    }

    /// "let a = 1, b: Int" has two.
    private func variables(_ start: Int, _ keyword: Int, _ modifiers: [String], _ limit: Int) -> [Variable] {
        var found: [(at: Int, type: Range<Int>, value: Range<Int>, accessors: Range<Int>)] = []
        var i = keyword
        repeat {
            let nameAt = i + 1
            i = source.after(nameAt)
            var type = i..<i
            if at(i).at(":") {
                type = i + 1..<afterType(i + 1, limit)
                i = type.upperBound
            }
            var value = i..<i
            if at(i).at("=") {
                value = i + 1..<afterValue(i + 1, limit)
                i = value.upperBound
            }
            var accessors = i..<i
            if at(i).at("{") && (value.isEmpty || at(i + 1).at("didSet", "willSet")) {
                accessors = i + 1..<source.pair(i)
                i = source.after(i)
            }
            found.append((nameAt, type, value, accessors))
        } while at(i).at(",") && i < limit
        return found.map {
            Variable(
                name: at($0.at).text, nameAt: $0.at, all: start..<i, modifiers: modifiers + [at(keyword).text],
                type: $0.type,
                value: $0.value, accessors: $0.accessors)
        }
    }

    /// An expression, without the braces of the observers after it.
    private func afterValue(_ from: Int, _ limit: Int) -> Int {
        let end = afterExpression(from, limit)
        let observers = source.outside(from..<end).first {
            $0 > from && at($0).at("{") && at($0 + 1).at("didSet", "willSet")
        }
        return observers ?? end
    }

    private func type(_ start: Int, _ keyword: Int, _ modifiers: [String], _ limit: Int) -> TypeDeclaration {
        var nameAt = keyword + 1
        while at(nameAt + 1).at(".") { nameAt += 2 }
        var i = nameAt + 1
        let isGeneric = at(i).at("<")
        if isGeneric { i = max(afterAngles(i), i + 1) }
        let clause = i
        var supertypes: [Supertype] = []
        if at(i).at(":") {
            repeat {
                let first = i + 1
                i = max(afterType(first, limit), first + 1)
                supertypes.append(Supertype(name: supertypeName(first..<i), all: first..<i))
            } while at(i).at(",") && i < limit
        }
        let clauseRange = clause..<i
        while i < limit && !at(i).at("{") { i += 1 }
        let body = at(i).at("{") ? i + 1..<source.pair(i) : i..<i
        if at(i).at("{") { i = source.after(i) }
        var imports: [String] = []
        return TypeDeclaration(
            name: at(nameAt).text, nameAt: nameAt, keyword: at(keyword).text, all: start..<i, modifiers: modifiers,
            isGeneric: isGeneric, supertypes: supertypes, supertypeClause: clauseRange, body: body,
            members: scan(body, &imports))
    }

    /// "Filter" of "Codeupipe.Filter", "@unchecked Sendable" and "FilterOf<Order>".
    private func supertypeName(_ range: Range<Int>) -> String {
        let words = range.prefix { !at($0).at("<") }.filter { at($0).isWord }
        return words.last.map { at($0).text } ?? ""
    }

    static let modifiers: Set<String> = [
        "public", "private", "fileprivate", "internal", "open", "package", "final", "static", "mutating", "nonmutating",
        "override",
        "required", "convenience", "lazy", "weak", "unowned", "indirect", "nonisolated", "dynamic", "prefix", "postfix",
        "infix",
        "consuming", "borrowing", "distributed",
    ]
}
