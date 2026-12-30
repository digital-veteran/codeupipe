// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// What the shape of an expression shows of its type.
struct Shown: Equatable {
    let kind: KeyKind
    /// A number that is an Int.
    var isWhole = false
    var isOptional = false
    /// A number of literals only: it can be an Int or a Double.
    var isLiteral = false
}

/// Says which type an expression has, from its shape: a number, a Bool, a String, or nil when the shape does not show it.
///
/// Nil is always safe: the key then keeps a value of any type, as in the Payload.
struct InferKind {
    /// How many expressions one answer can look at. Values that are made from each other can be very many.
    final class Budget { var left = 2_000 }

    let file: SourceFile
    var type: TypeDeclaration?
    var method: Function?
    let index: SourceIndex
    /// The names of the Payload in the method.
    var payloads: Set<String> = []
    /// The tokens of the method that declare a name.
    var locals: Set<Int> = []
    var budget = Budget()

    private var code: Source { file.code }

    private func at(_ i: Int) -> Token { file.code.at(i) }

    /// The type of the expression, when it cannot be nil.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    func of(_ range: Range<Int>) -> Shown? {
        guard let shown = infer(range, 0), !shown.isOptional else { return nil }
        return shown
    }

    private static let questions: Set<String> = ["||", "&&", "==", "!=", "===", "!==", "<", ">", "<=", ">="]
    private static let operators: Set<String> = questions.union(["+", "-", "*", "/", "%", "?", ":"])
    private static let known: Set<String> = questions.union([
        "+", "-", "*", "/", "%", ".", "?.", "?", ":", "!", "??", "(", "[",
    ])

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func infer(_ given: Range<Int>, _ depth: Int) -> Shown? {
        let range = given.drop { at($0).at("try", "await", "try!") }
        budget.left -= 1
        guard let first = range.first, depth <= 40, budget.left > 0 else { return nil }
        var tokens: [Int] = []
        var i = first
        while i < range.upperBound {
            // Of "f<Int>(1)", the "<" is not a question.
            let angles = Scanner(code).afterAngles(i)
            if angles > i, at(angles).at("(", "."), !code.hasSpaceBefore(i) {
                i = angles
                continue
            }
            tokens.append(i)
            i = code.after(i)
        }
        if tokens.contains(where: {
            at($0).kind == .symbol && !at($0).at(InferKind.known) || at($0).at("switch", "if", "throw", "return", "try?")
        }) {
            return nil
        }
        let isBinary = { (i: Int) in i > first && code.hasSpaceBefore(i) && code.hasSpaceBefore(i + 1) }
        let last = { (wanted: Set<String>) in tokens.last { at($0).at(wanted) && isBinary($0) } }
        if let question = tokens.first(where: { at($0).at("?") && isBinary($0) }) {
            guard let colon = tokens.last(where: { at($0).at(":") }), colon > question else { return nil }
            return same(infer(question + 1..<colon, depth + 1), infer(colon + 1..<range.upperBound, depth + 1))
        }
        if last(InferKind.questions) != nil { return Shown(kind: .bool) }
        if let nilOr = tokens.first(where: { at($0).at("??") }) {
            guard var left = infer(first..<nilOr, depth + 1), let right = infer(nilOr + 1..<range.upperBound, depth + 1)
            else { return nil }
            left.isOptional = false
            return same(left, right)
        }
        if tokens.contains(where: { at($0).at("is") }) { return Shown(kind: .bool) }
        if let cast = last(["as", "as?", "as!"]) {
            guard var shown = ofType(cast + 1..<range.upperBound) else { return nil }
            shown.isOptional = shown.isOptional || at(cast).at("as?")
            return shown
        }
        if let sign = last(["+", "-"]) ?? last(["*", "/", "%"]) {
            guard let left = infer(first..<sign, depth + 1), let right = infer(sign + 1..<range.upperBound, depth + 1),
                left.kind == .number || (left.kind == .string && at(sign).at("+")), !left.isOptional, !right.isOptional
            else { return nil }
            return same(left, right)
        }
        // "a*b", with no space, is not read.
        if tokens.contains(where: { $0 != first && at($0).at(InferKind.operators) }) { return nil }
        if at(first).at("!") { return Shown(kind: .bool) }
        if at(first).at("-", "+") { return infer(first + 1..<range.upperBound, depth + 1) }
        return value(range, tokens, depth)
    }

    /// Two values that have one type in Swift: a literal takes the type of the other.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func same(_ one: Shown?, _ other: Shown?) -> Shown? {
        guard let one, let other, one.kind == other.kind else { return nil }
        let isOptional = one.isOptional || other.isOptional
        if one.isLiteral && other.isLiteral {
            return Shown(kind: one.kind, isWhole: one.isWhole && other.isWhole, isOptional: isOptional, isLiteral: true)
        }
        let typed = one.isLiteral ? other : one
        if !one.isLiteral && !other.isLiteral && one.isWhole != other.isWhole { return nil }
        return Shown(kind: typed.kind, isWhole: typed.isWhole, isOptional: isOptional)
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func ofType(_ range: Range<Int>) -> Shown? {
        guard !range.isEmpty else { return nil }
        let isOptional = at(range.upperBound - 1).at("?")
        switch code.line(isOptional ? range.dropLast() : range) {
        case "Double", "Swift.Double": return Shown(kind: .number, isOptional: isOptional)
        case "Int", "Swift.Int": return Shown(kind: .number, isWhole: true, isOptional: isOptional)
        case "Bool", "Swift.Bool": return Shown(kind: .bool, isOptional: isOptional)
        case "String", "Swift.String": return Shown(kind: .string, isOptional: isOptional)
        default: return nil
        }
    }

    /// A literal, a name, a call, or a member of one of them.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func value(_ range: Range<Int>, _ tokens: [Int], _ depth: Int) -> Shown? {
        let first = range.lowerBound
        if at(range.upperBound - 1).at("!") {
            guard var shown = infer(range.dropLast(), depth + 1) else { return nil }
            shown.isOptional = false
            return shown
        }
        if index.isModule(file, first) { return infer(range.dropFirst(2), depth + 1) }
        if let dot = tokens.last(where: { at($0).at(".", "?.") }) {
            guard var shown = member(range, dot, depth) else { return nil }
            // "a?.b.c" can be nil too.
            shown.isOptional = shown.isOptional || tokens.contains { at($0).at("?.") }
            return shown
        }
        let isOne = code.after(first) == range.upperBound
        if at(first).at("("), isOne { return infer(first + 1..<range.upperBound - 1, depth + 1) }
        if isOne && [.string, .template].contains(at(first).kind) { return Shown(kind: .string) }
        if range.count == 1 {
            if at(first).kind != .number { return name(first, depth) }
            let text = at(first).text
            let isWhole = text.hasPrefix("0x") || text.hasPrefix("0b") || !text.contains { ".eE".contains($0) }
            return Shown(kind: .number, isWhole: isWhole, isLiteral: true)
        }
        guard at(first).isWord, at(first + 1).at("("), code.after(first + 1) == range.upperBound else { return nil }
        if declared(at(first).text).count > 0 { return nil }  // A local function.
        return call(at(first).text, Scanner(code).split(first + 2..<range.upperBound - 1), depth)
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func member(_ range: Range<Int>, _ dot: Int, _ depth: Int) -> Shown? {
        let first = range.lowerBound
        let name = at(dot + 1).text
        let isCall = at(dot + 2).at("(") && code.after(dot + 2) == range.upperBound
        guard isCall || dot + 2 == range.upperBound, dot > first else { return nil }
        if dot == first + 1 {
            if at(first).at("self", "Self") { return isCall ? call(name, [], depth) : self.name(dot + 1, depth) }
            if payloads.contains(at(first).text) { return name == "has" ? Shown(kind: .bool) : nil }
            // A function or a constant of a type of the files: "RateService.rate(for: tier)".
            if let owner = try? index.type(at(first).text, from: file) {
                let there = InferKind(file: owner.file, type: owner.type, index: index, budget: budget)
                let functions = owner.type.functions.filter { $0.name == name }
                if isCall { return functions.count == 1 ? there.ofType(functions[0].result) : nil }
                return there.memberOf(owner.type, name, depth)
            }
        }
        // A type or an extension of the files can have a member with the name of one of the library.
        let extended = index.extensions(with: name, from: file)
        if !extended.isEmpty {
            let found = extended.flatMap { one in
                one.type!.functions.filter { $0.name == name }.map { (one.file, $0.result) }
            }
            return isCall && found.count == 1 ? InferKind(file: found[0].0, index: index).ofType(found[0].1) : nil
        }
        if index.declaresMember(name) { return nil }
        let own = infer(range.lowerBound..<dot, depth + 1)
        if isCall {
            switch name {
            case "rounded", "squareRoot": return own?.kind == .number && own?.isWhole == false ? Shown(kind: .number) : nil
            case "uppercased", "lowercased", "trimmingCharacters", "replacingOccurrences": return Shown(kind: .string)
            case "hasPrefix", "hasSuffix", "contains", "allSatisfy", "isMultiple": return Shown(kind: .bool)
            default: return nil
            }
        }
        switch name {
        case "number": return Shown(kind: .number, isOptional: true)
        case "bool": return Shown(kind: .bool, isOptional: true)
        case "string": return Shown(kind: .string, isOptional: true)
        case "count": return Shown(kind: .number, isWhole: true)
        case "isEmpty", "isNaN", "isFinite", "isInfinite", "isNull": return Shown(kind: .bool)
        case "description": return Shown(kind: .string)
        case "magnitude": return own?.kind == .number ? own : nil
        default: return nil
        }
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func name(_ i: Int, _ depth: Int) -> Shown? {
        let name = at(i).text
        if ["true", "false"].contains(name) { return Shown(kind: .bool) }
        if !at(i).isWord { return nil }
        if let method, !at(i - 1).at(".") {
            let declared = declared(name)
            if let one = declared.first {
                // A parameter of a closure, or of a loop, or a part of a tuple, has a type that is not shown.
                guard declared.count == 1, at(one - 1).at("let", "var"), let body = method.body else { return nil }
                return local(one, i, body, depth)
            }
            if let parameter = method.parameters.first(where: { $0.name == name }) { return ofType(parameter.type) }
        }
        if let type, type.variables.contains(where: { $0.name == name }) { return memberOf(type, name, depth) }
        guard let constant = index.variable(name, from: file) else { return nil }
        return InferKind(file: constant.file, index: index, budget: budget).ofVariable(constant.variable, depth)
    }

    private func declared(_ name: String) -> [Int] { locals.filter { at($0).text == name } }

    private func memberOf(_ type: TypeDeclaration, _ name: String, _ depth: Int) -> Shown? {
        type.variables.first { $0.name == name }.flatMap {
            InferKind(file: file, type: type, index: index, budget: budget).ofVariable($0, depth)
        }
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func ofVariable(_ variable: Variable, _ depth: Int) -> Shown? {
        if !variable.type.isEmpty { return ofType(variable.type) }
        return kept(infer(variable.value, depth + 1))
    }

    /// A name that keeps a literal has a type: "let a = 1" is an Int.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func kept(_ shown: Shown?) -> Shown? {
        guard var shown else { return nil }
        shown.isLiteral = false
        return shown
    }

    /// let total: Double = .., if let total = .., guard let total = .. else
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func local(_ name: Int, _ use: Int, _ body: Range<Int>, _ depth: Int) -> Shown? {
        let before = at(name - 2)
        let isBinding = before.at("if", "guard", "while") || (before.at(",") && !code.startsLine(name + 1))
        guard scope(name, isBinding, body).contains(use) else { return nil }
        if at(name + 1).at(":") && !isBinding {
            return ofType(name + 2..<Scanner(code).afterType(name + 2, body.upperBound))
        }
        guard at(name + 1).at("=") else { return nil }
        if !isBinding { return kept(infer(name + 2..<Scanner(code).afterExpression(name + 2, body.upperBound), depth + 1)) }
        var end = name + 2
        while end < body.upperBound && !at(end).at(",", "{", "else") { end = code.after(end) }
        guard var shown = kept(infer(name + 2..<end, depth + 1)) else { return nil }
        shown.isOptional = false
        return shown
    }

    /// Where a name of "let" is that value: after the statement, up to the end of the braces around it. That of an "if" is in
    /// its block.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func scope(_ name: Int, _ isBinding: Bool, _ body: Range<Int>) -> Range<Int> {
        var open = code.enclosing(name, body)
        while let one = open, !at(one).at("{") { open = code.enclosing(one, body) }
        let end = open.map(code.pair) ?? body.upperBound
        if !isBinding { return min(Scanner(code).afterExpression(name, end), end)..<end }
        let next = { (wanted: Set<String>) in (name..<end).first { at($0).at(wanted) } ?? end }
        var first = name - 2
        while first > body.lowerBound && !at(first).at("if", "guard", "while", ";") {
            first = min(code.pair(first), first) - 1
        }
        if at(first).at("guard") { return next([",", "else"])..<end }
        // The value of the name cannot have braces that are not in a bracket.
        let block = code.outside(name..<end).first { at($0).at("{") } ?? end
        return min(next([","]), block)..<code.after(block)
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private func call(_ name: String, _ given: [Range<Int>], _ depth: Int) -> Shown? {
        let own = (type?.functions ?? []).filter { $0.name == name }
        let found = own.isEmpty ? index.functions(name, from: file).map { ($0.file, $0.function) } : own.map { (file, $0) }
        if !found.isEmpty {
            let isOne = found.count == 1 && !found[0].1.isGeneric
            return isOne ? InferKind(file: found[0].0, index: index).ofType(found[0].1.result) : nil
        }
        if !index.units(name, from: file).isEmpty { return nil }
        let kinds = given.map { infer($0, depth + 1) }
        let label = given.first.map { at($0.lowerBound + 1).at(":") ? at($0.lowerBound).text : "" } ?? ""
        let one = kinds.first ?? nil
        switch name {
        case "Double", "Int":
            // Double("1") can be nil.
            guard given.count == 1, one?.kind == .number, one?.isOptional == false else { return nil }
            return Shown(kind: .number, isWhole: name == "Int")
        case "String":
            return label.isEmpty && one != nil || ["describing", "repeating", "format"].contains(label)
                ? Shown(kind: .string) : nil
        case "round", "floor", "ceil", "sqrt":
            return one?.kind == .number && one?.isOptional == false ? Shown(kind: .number) : nil
        case "abs", "max", "min":
            let all = kinds.reduce(one) { same($0, $1) }
            return all?.kind == .number && all?.isOptional == false ? all : nil
        default: return nil
        }
    }
}
