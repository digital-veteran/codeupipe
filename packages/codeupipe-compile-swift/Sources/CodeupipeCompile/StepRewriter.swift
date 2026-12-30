// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// Writes a step as a type of the module: the same type, on plain data in place of the Payload.
///
/// The type keeps its members and its code. Only what it does with the Payload changes: payload.get("price")?.number becomes
/// the field, payload.price. Each other use of the Payload is refused, so no use can go by unseen. The rewriter runs two
/// times: the first run finds the types of the keys, the second writes the code.
struct StepRewriter {
    private let index: SourceIndex
    private let use: StepUse
    private(set) var keys: Keys
    private(set) var parts: ModuleParts
    private let data: String

    private let file: SourceFile
    private let type: TypeDeclaration
    private var rewrite: Rewrite
    private var method: Function?
    /// The tokens of the method that declare a name, and those names.
    private var locals: Set<Int> = []
    private var localNames: Set<String> = []
    private var settings: [String: String] = [:]
    private var payloads: Set<String> = []

    private static let noState = "a step does not change its settings. Keep what a run changes in the Payload"
    private static let writes: Set<String> = ["insert", "remove", "merge"]
    private static let accessors: [String: KeyKind] = ["number": .number, "bool": .bool, "string": .string]

    init(index: SourceIndex, use: StepUse, keys: Keys, parts: ModuleParts, data: String) {
        self.index = index
        self.use = use
        self.keys = keys
        self.parts = parts
        self.data = data
        file = use.file
        type = use.type
        rewrite = Rewrite(use.file, use.type.all)
    }

    private var code: Source { file.code }

    private func at(_ i: Int) -> Token { file.code.at(i) }

    /// The code of the type, with the name.
    // cup: allow-plain used by the Filters that type the keys and write the steps
    mutating func rewrite(_ name: String) throws -> String {
        rewrite = Rewrite(file, type.all)
        parts.use(file)
        let role = code.role(of: type)!
        let others = type.supertypes.filter { !["", "Async"].map { $0 + role.name }.contains($0.name) }
        if let other = others.first(where: { !at($0.all.upperBound - 1).at("Sendable") }) {
            throw Refusal(file, other.all.lowerBound, "a step with another supertype is not compiled")
        }
        if type.initializers.count > 1 {
            throw Refusal(file, type.initializers[1].nameAt, "a step with two inits is not compiled")
        }
        if !["struct", "class"].contains(type.keyword) {
            throw Refusal(file, type.nameAt, "a step is a struct or a final class")
        }
        try file.noConditions(type.all)
        try noState(type)
        settings = try readSettings()
        ModuleParts.makePrivate(&rewrite, file, type.all)
        // ": Filter"
        let sendable = others.first.map { code.line($0.all) }
        rewrite.put(
            type.supertypeClause,
            ": "
                + (role.name == "Hook" ? ["Observer", sendable].compactMap { $0 } : [sendable ?? "Sendable"]).joined(
                    separator: ", "))
        for function in type.functions { try rewriteMethod(function) }
        try names(name)
        return try rewrite.text()
    }

    /// A step keeps nothing between runs.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private func noState(_ of: TypeDeclaration) throws {
        for one in of.variables where one.accessors.isEmpty {
            // A call does not change a struct, so its "var" is only a setting with a default.
            let canChange = !one.isConstant && !(of.keyword == "struct" && one.isStored && !one.modifiers.contains("lazy"))
            if canChange || index.keepsState(file, one, in: of) { throw Refusal(file, one.nameAt, StepRewriter.noState) }
        }
        for inner in of.types {
            if let one = index.staticState(file, inner) { throw Refusal(file, one.nameAt, StepRewriter.noState) }
        }
    }

    /// The members of a step that are text: those that a key can be.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private func readSettings() throws -> [String: String] {
        let initializer = type.initializers.first
        let stored = type.variables.filter(\.isStored)
        // An init that Swift makes takes the members, in their order.
        let takes: [(label: String, name: String, value: Range<Int>)] =
            initializer?.parameters.map { ($0.label, $0.name, $0.value) }
            ?? stored.filter { !($0.isConstant && !$0.value.isEmpty) }.map { ($0.name, $0.name, $0.value) }
        var given: [String: String] = [:]
        var next = 0
        for argument in use.arguments {
            guard
                let place = takes[next...].firstIndex(where: { $0.label == (argument.label.isEmpty ? "_" : argument.label) })
            else {
                throw Refusal(use.madeIn, use.madeAt, "`\(type.name)` does not take these settings")
            }
            for skipped in takes[next..<place] { given[skipped.name] = try index.text(in: file, skipped.value) }
            next = place + 1
            given[takes[place].name] = try text(argument.code)
        }
        for left in takes[next...] { given[left.name] = try index.text(in: file, left.value) }

        var found: [String: String] = initializer == nil ? given : [:]
        for one in type.variables where one.isConstant && !one.value.isEmpty {
            found[one.name] = try index.text(in: file, one.value) ?? found[at(one.value.lowerBound).text]
        }
        guard let initializer, let body = initializer.body else { return found }
        let hidden = Locals(code).names(body)
        for one in stored where !(one.isConstant && !one.value.isEmpty) {
            // "self.key = key". What is said of the member two times is not followed: "self.key += other".
            let uses = body.filter { at($0).at(one.name) && (!at($0 - 1).at(".") || at($0 - 2).at("self")) }
            let written = uses.filter { at($0 + 1).at("=") }
            guard written.count == 1, let i = written.first, one.value.isEmpty else { continue }
            if !hidden.isDisjoint(with: [one.name]) || (!one.isConstant && isChanged(one.name, body, i)) { continue }
            let value = i + 2..<file.scanner.afterExpression(i + 2, body.upperBound)
            if value.contains(where: { hidden.contains(at($0).text) }) { continue }
            let isParameter = value.contains { one in initializer.parameters.contains { at(one).at($0.name) } }
            found[one.name] =
                isParameter ? (value.count == 1 ? given[at(value.lowerBound).text] : nil) : try index.text(in: file, value)
        }
        return found
    }

    /// The name has another use in the init than "self.key = key", as the member or as the parameter.
    private func isChanged(_ name: String, _ body: Range<Int>, _ written: Int) -> Bool {
        body.contains { i in
            at(i).at(name) && i != written && i != written + 2
        }
    }

    /// The text that the code of an argument is.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private func text(_ argument: String) throws -> String? {
        let file = SourceFile(try Tokenizer.read("(an argument)", argument), home: use.madeIn.code.path)
        var all = 0..<file.code.tokens.count - 1
        while let first = all.first, file.code.at(first).at("("), file.code.after(first) == all.upperBound {
            all = first + 1..<all.upperBound - 1
        }
        return try index.text(in: file, all)
    }

    private func isPayload(_ type: Range<Int>) -> Bool {
        let last = code.line(type).split(separator: " ").last
        return last == "Payload" || last == "Codeupipe.Payload"
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func rewriteMethod(_ function: Function) throws {
        method = function
        payloads = []
        for parameter in function.parameters where isPayload(parameter.type) {
            let last = parameter.type.upperBound - 1
            rewrite.put((at(last - 1).at(".") ? last - 2 : last)..<last + 1, data)
            payloads.insert(parameter.name)
        }
        guard let body = function.body else { return }
        locals = Locals(code).tokens(body)
        localNames = Locals(code).names(body).union(function.parameters.map(\.name))
        var i = body.lowerBound
        while i < body.upperBound { i = try rewrite(at: i, body) }
    }

    /// Rewrites what starts at the token, and gives the index of the next token to look at.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func rewrite(at i: Int, _ body: Range<Int>) throws -> Int {
        let payload = at(i).text
        guard at(i).isWord, payloads.contains(payload), !at(i - 1).at(".", "?.") else { return i + 1 }
        // "total(payload: payload)"
        if at(i + 1).at(":"), at(i - 1).at("(", ",") { return i + 1 }
        if at(i + 1).at("="), !at(i - 1).at("let", "var"), let end = copied(i + 2), isStatement(i, end - 1) {
            // payload = draft
            if end > i + 3 { rewrite.put(i + 3..<end, "") }
            return end
        }
        if at(i - 1).at("let", "var", "for", "func", "case") || at(i + 1).at("=", "in", ":")
            || (at(i + 1).at(",") && code.enclosing(i, body).map { at($0).at("{") } == true)
        {
            throw Refusal(
                file, i, "`\(payload)` is the name of the Payload and of another value. Give the other one a name of its own"
            )
        }
        if let end = keptCopy(i) { return end }
        guard at(i + 1).at("."), at(i + 3).at("(") else {
            if givenToMethod(i, body) { return i + 1 }
            throw Refusal(
                file, i, "the Payload is given to other code. Use only get, has, insert, remove, merge, copy and toDict")
        }
        let name = at(i + 2).text
        let close = code.pair(i + 3)
        let given = file.scanner.split(i + 4..<close)
        switch (name, given.count) {
        case ("get", 1), ("get", 2): return try get(payload, i, given, close)
        case ("has", 1):
            rewrite.put(i..<close + 1, "(\(payload).\(try key(given[0]).field) != nil)")
            return close + 1
        case ("toDict", 0):
            rewrite.put(i..<close + 1, "cupToDict(\(payload))")
            return close + 1
        case ("copy", 0):
            throw Refusal(file, i, "a copy of the Payload is kept in a name: var draft = payload.copy()")
        default: break
        }
        if !StepRewriter.writes.contains(name) {
            throw Refusal(
                file, i + 2,
                "`\(name)` of the Payload is not in plain data. Use only get, has, insert, remove, merge, copy and toDict")
        }
        if !isStatement(i, close) { throw Refusal(file, i, "write one key in each statement, not in an expression") }
        switch (name, given.count) {
        case ("remove", 1):
            rewrite.put(i..<close + 1, "\(payload).\(try key(given[0]).field) = nil")
            return close + 1
        case ("insert", 2):
            return try write(given[0], given[1], i..<given[1].lowerBound, "\(payload).", given[1].upperBound..<close + 1)
        case ("merge", 1): return try merge(payload, i, given[0], close, body)
        default: throw Refusal(file, i, "the arguments of `\(name)` are not those of the Payload")
        }
    }

    private func isStatement(_ i: Int, _ close: Int) -> Bool {
        let before = at(i - 1)
        let isAfterValue = before.at(Set(["(", ",", "=", "[", "return", "try", "??", "?", "+", "&&", "||", "=="]))
        let starts =
            before.at("{", "}", ";", "in", "else") || (before.at(":") && at(i - 2).kind != .end)
            || (code.startsLine(i) && !isAfterValue)
        let after = at(close + 1)
        return starts && (after.at("}", ";") || (code.startsLine(close + 1) && !after.at(".", "?.", "??")))
    }

    /// The end of "draft", or of "draft.copy()", for a name of a Payload that is alone in its place.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private func copied(_ i: Int) -> Int? {
        guard at(i).isWord, payloads.contains(at(i).text) else { return nil }
        let end = at(i + 1).at(".") && at(i + 2).at("copy") && at(i + 3).at("(") && at(i + 4).at(")") ? i + 5 : i + 1
        return code.startsLine(end) || at(end).at("}", ";") ? end : nil
    }

    /// var draft = payload, var draft: Payload = payload.copy()
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func keptCopy(_ i: Int) -> Int? {
        guard at(i - 1).at("="), let end = copied(i) else { return nil }
        let isTyped = at(i - 2).at("Payload") && at(i - 3).at(":")
        let name = isTyped ? i - 4 : i - 2
        guard at(name).isWord, at(name - 1).at("let", "var") else { return nil }
        if isTyped { rewrite.put(i - 2..<i - 1, data) }
        if end > i + 1 { rewrite.put(i + 1..<end, "") }
        payloads.insert(at(name).text)
        return end
    }

    /// A method of the type that takes a Payload takes the plain data.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private func givenToMethod(_ i: Int, _ body: Range<Int>) -> Bool {
        let isAlone = at(i - 1).at("(", ",", "&", ":") && at(i + 1).at(")", ",")
        guard isAlone, let open = code.enclosing(i, body), at(open).at("(") else { return false }
        return type.functions.contains { at(open - 1).at($0.name) && $0.parameters.contains { isPayload($0.type) } }
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func key(_ range: Range<Int>) throws -> Key {
        let isOwn = range.count == 3 && at(range.lowerBound).at("self", "Self")
        let first = isOwn ? range.upperBound - 1 : range.lowerBound
        var found = range.count == 1 ? CodeupipeCompile.text(of: at(first)) : nil
        if found == nil && (range.count == 1 || isOwn) && (isOwn || !isLocal(at(first).text)) {
            found = settings[at(first).text]
        }
        if found == nil && !isOwn && !isLocal(at(first).text)
            && !type.variables.contains(where: { $0.name == at(first).text })
        {
            found = try index.text(in: file, range) ?? ownText(range)
        }
        guard let found else {
            throw Refusal(
                file, range.lowerBound, "the key is not text in the code. Write the key, or give it to the step as a setting"
            )
        }
        return keys.at(found)
    }

    /// Keys.total, of an enum in the step.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private func ownText(_ range: Range<Int>) throws -> String? {
        guard range.count == 3, let owner = type.types.first(where: { $0.name == at(range.lowerBound).text }) else {
            return nil
        }
        let constant = owner.variables.first { $0.name == at(range.upperBound - 1).text && $0.isConstant }
        return try constant.flatMap { try index.text(in: file, $0.value) }
    }

    /// A parameter, or a local value, hides a member and a constant with its name.
    private func isLocal(_ name: String) -> Bool {
        method != nil && localNames.contains(name)
    }

    private func shown(_ range: Range<Int>) -> Shown? {
        InferKind(file: file, type: type, method: method, index: index, payloads: payloads, locals: locals)
            .of(range)
    }

    /// The kind of ".number" at a token.
    private func kindAt(_ i: Int) -> KeyKind? { at(i + 1).at("(") ? nil : StepRewriter.accessors[at(i).text] }

    /// payload.get("price")?.number, payload.get("price")!.number!, payload.get("price", 0).number
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func get(_ payload: String, _ i: Int, _ given: [Range<Int>], _ close: Int) throws -> Int {
        let key = try key(given[0])
        let field = "\(payload).\(key.field)"

        if given.count == 2 {
            let kind = at(close + 1).at(".") ? kindAt(close + 2) : nil
            let isTyped = kind != nil && shown(given[1])?.kind == kind
            keys.see(key.name, isTyped ? kind! : .any)
            let isSure = at(close + 3).at("!")
            let end = !isTyped || !key.isTyped ? close + 1 : close + (isSure ? 4 : 3)
            let open = !isTyped || !key.isTyped ? "cupGet(\(field), " : isSure ? "(\(field) ?? " : "Optional(\(field) ?? "
            rewrite.putUpTo(i..<given[1].lowerBound, open)
            rewrite.put(given[1].upperBound..<end, ")")
            return given[1].lowerBound
        }
        // "payload.get("price") == nil" asks only if there is a value.
        let asks = at(close + 1).at("==", "!=") && at(close + 2).at("nil")
        let isForced = at(close + 1).at("!") && at(close + 2).at(".") && at(close + 4).at("!")
        let kind = at(close + 1).at("?.") ? kindAt(close + 2) : isForced ? kindAt(close + 3) : nil
        if !asks { keys.see(key.name, kind ?? .any) }
        // The "!" of a value that is not there fails, as in the pipeline.
        let end = kind != nil && key.isTyped ? close + (isForced ? 4 : 3) : close + 1
        rewrite.put(i..<end, field)
        return end
    }

    /// "payload.price = value": before is all that comes before the value, and after all that comes after it. It gives the
    /// index of the value.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func write(
        _ name: Range<Int>, _ given: Range<Int>, _ before: Range<Int>, _ target: String, _ after: Range<Int>
    ) throws -> Int {
        let key = try key(name)
        let value = plainValue(given)
        let shown = shown(value)
        keys.see(key.name, shown?.kind ?? .any)
        if !key.isTyped {
            rewrite.putUpTo(before, "\(target)\(key.field) = cupValue(")
            end(given, after, ")")
            return given.lowerBound
        }
        let isWhole = shown?.isWhole == true
        let isOne = value.count == 1 || (value.count == 2 && at(value.lowerBound).at("-"))
        // "7 / 2" is 3 for the Payload, and 3.5 for a Double.
        let (open, close) =
            !isWhole || (shown!.isLiteral && isOne)
            ? ("", "") : shown!.isLiteral ? ("Double((", ") as Int)") : ("Double(", ")")
        rewrite.putUpTo(before.lowerBound..<value.lowerBound, "\(target)\(key.field) = \(open)")
        end(value, value.upperBound..<after.upperBound, close)
        return value.lowerBound
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func end(_ value: Range<Int>, _ after: Range<Int>, _ text: String) {
        if after.isEmpty { rewrite.behind(value.upperBound - 1, text) } else { rewrite.putBehind(after, text) }
    }

    /// The "x" of Value(x), and of .number(x).
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private func plainValue(_ range: Range<Int>) -> Range<Int> {
        var first = range.lowerBound
        if at(first).at("Value"), at(first + 1).at(".") { first += 1 }
        let isMade = at(first).at("Value") || (at(first).at(".") && at(first + 1).at("number", "bool", "string"))
        let open = at(first).at(".") ? first + 2 : first + 1
        guard isMade, at(open).at("("), code.after(open) == range.upperBound, open + 1 < range.upperBound - 1 else {
            return range
        }
        let inside = open + 1..<range.upperBound - 1
        return shown(inside) == nil ? range : inside
    }

    /// merge(draft), merge(["a": 1, "b": 2]), merge(Payload(["a": 1]))
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func merge(_ payload: String, _ i: Int, _ given: Range<Int>, _ close: Int, _ body: Range<Int>) throws
        -> Int
    {
        if given.count == 1, payloads.contains(at(given.lowerBound).text) {
            rewrite.put(i..<close + 1, "cupMerge(&\(payload), \(at(given.lowerBound).text))")
            return close + 1
        }
        var all = given
        if at(all.lowerBound).at("Codeupipe") { all = all.dropFirst(2) }
        if at(all.lowerBound).at("Payload"), at(all.lowerBound + 1).at("("), code.after(all.lowerBound + 1) == all.upperBound
        {
            all = all.lowerBound + 2..<all.upperBound - 1
        }
        let isLiteral = all.isEmpty || (at(all.lowerBound).at("[") && code.after(all.lowerBound) == all.upperBound)
        guard isLiteral else {
            throw Refusal(
                file, given.lowerBound,
                "a merge of a Payload that this step did not make is not compiled. Merge a copy, or [\"key\": value]")
        }
        let entries =
            all.count < 3 || (all.count == 3 && at(all.lowerBound + 1).at(":"))
            ? [] : file.scanner.split(all.lowerBound + 1..<all.upperBound - 1)
        var seen: Set<String> = []
        if entries.isEmpty {
            rewrite.put(i..<close + 1, "do {}")
            return close + 1
        }
        // The values come first, and then the keys change: a value can read what the merge writes.
        let indent = "\n" + String(repeating: " ", count: max(0, at(i).col - 1))
        var from = i
        var open = "do {\(indent)    var cupPatch = \(data)()"
        for (n, entry) in entries.enumerated() {
            guard let colon = code.outside(entry).first(where: { at($0).at(":") }) else {
                throw Refusal(file, entry.lowerBound, "write each entry of the merge as \"key\": value")
            }
            if !seen.insert(try key(entry.lowerBound..<colon).name).inserted {
                throw Refusal(file, entry.lowerBound, "the key is two times in one merge. Keep one")
            }
            let value = colon + 1..<entry.upperBound
            // Up to the next entry, whose write takes the "," away.
            _ = try write(
                entry.lowerBound..<colon, value, from..<value.lowerBound, "\(open)\(indent)    cupPatch.",
                value.upperBound..<value.upperBound)
            open = ""
            from = value.upperBound
            if n == entries.count - 1 { break }
        }
        rewrite.put(from..<close + 1, "\(open)\(indent)    cupMerge(&\(payload), cupPatch)\(indent)}")
        for entry in entries {
            // The values are rewritten too: they can read the Payload.
            var at = code.outside(entry).first { self.at($0).at(":") }! + 1
            while at < entry.upperBound { at = try rewrite(at: at, body) }
        }
        return close + 1
    }

    /// The other names of the type: its own, and those of the files.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private mutating func names(_ name: String) throws {
        try parts.noOperators(file, type.all)
        let own = Set(type.variables.map(\.name) + type.functions.map(\.name) + type.types.map(\.name))
        for i in type.all where at(i).isWord && !rewrite.has(i) {
            let isMember = at(i - 1).at(".", "?.")
            if at(i).at(type.name) && !isMember {
                if name != type.name { rewrite.put(i..<i + 1, name) }
            } else if isMember || !own.contains(at(i).text) {
                try parts.look(file, i, &rewrite)
            }
        }
    }
}
