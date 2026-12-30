// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// The constants, functions and types that the steps use, as declarations inside of the enum of the module; the extensions
/// that they use, which are outside of it; and the imports of their files.
struct ModuleParts {
    private let index: SourceIndex
    private let module: String
    private(set) var helpers: [String] = []
    private(set) var extensions: [String] = []
    /// Each name with the declarations that it means.
    private var names: [String: [String]] = [:]
    /// The file of each member that an extension adds: "String.shout()".
    private var members: [String: String] = [:]
    private var written: Set<String> = []
    private var found: Set<String> = []

    init(index: SourceIndex, module: String) {
        self.index = index
        self.module = module
    }

    /// The names that each module has.
    static let taken: Set<String> = [
        "Value", "State", "StepFailure", "Observer", "run", "runAsync", "runObserved",
        // What the code of each module uses.
        "Array", "Bool", "CancellationError", "ContinuousClock", "CustomStringConvertible", "Dictionary", "Double",
        "Duration", "Equatable", "Error", "Int", "Int64", "Optional", "Sendable", "String", "Swift", "abs",
    ]
    private static let library: Set<String> = [
        "Payload", "Pipeline", "PipelineOf", "State", "StepFailure", "KeyPredicate", "KeyType", "Filter", "FilterOf", "Tap",
        "TapOf",
        "Predicate", "PredicateOf", "Hook", "HookOf", "AsyncFilter", "AsyncTap", "AsyncHook", "ValueConvertible", "Stamped",
    ]

    /// The file has code in the module, so its imports are in it too.
    mutating func use(_ file: SourceFile) { found.formUnion(file.file.imports) }

    /// The imports of the module, in the order of their names. Those of the files, and of codeupipe, are not in it.
    func imports() -> [String] {
        found.filter { line in
            // "import struct Shop.Order"
            let name = String(line.split(separator: " ").last!.split(separator: ".").first!)
            return name != "Codeupipe" && !index.isOurs(name)
        }.sorted()
    }

    func isHelper(_ name: String) -> Bool { names[name] != nil }

    /// An operator of the files is a function outside of a type, which a module does not have.
    // cup: allow-plain part of LowerStepsFilter
    func noOperators(_ file: SourceFile, _ range: Range<Int>) throws {
        let code = file.code
        var i = range.lowerBound
        while i < range.upperBound {
            var end = i + 1
            if code.at(i).kind == .symbol && !code.at(i).at(ModuleParts.brackets) {
                while code.at(end).kind == .symbol && !code.hasSpaceBefore(end) && !code.at(end).at(ModuleParts.brackets) {
                    end += 1
                }
                if index.declaresOperator(code.code(i..<end)) {
                    throw Refusal(
                        file, i, "an operator of the files is not compiled. Write a function, or declare it in its type")
                }
            }
            i = end
        }
    }

    private static let brackets: Set<String> = ["(", ")", "[", "]", "{", "}", ",", ";", ":", "."]

    /// Looks at a name in code of the module: a declaration of the files goes into the module too, and "Shop." before a name
    /// goes away. Code outside of the enum gives its name before one of its members.
    // cup: allow-plain part of LowerStepsFilter
    mutating func look(_ file: SourceFile, _ i: Int, _ rewrite: inout Rewrite, outside: Bool = false) throws {
        let code = file.code
        let name = code.at(i).text
        if index.isModule(file, i) {
            rewrite.putUpTo(i..<i + 2, "")
            return
        }
        let isMember = code.at(i - 1).at(".", "?.") && !index.isModule(file, i - 2)
        if isMember {
            // A type of the files can have an extension: "price.cents()".
            for unit in index.extensions(with: name, from: file) where unit.type!.name != "Payload" { try extend(unit) }
            return
        }
        if isLabel(code, i) { return }
        let units = index.units(name, from: file)
        if units.isEmpty {
            if ModuleParts.library.contains(name) {
                throw Refusal(
                    file, i,
                    name == "Payload"
                        ? "the Payload is given to other code. Use it in the steps only"
                        : "`\(name)` of codeupipe is not in plain code")
            }
            if outside && name == "Value" { rewrite.before(i, "\(module).") }
            return
        }
        try help(file, i, name, units)
        if outside { rewrite.before(i, "\(module).") }
    }

    /// "f(rate: 1.0)" has names of its own.
    // cup: allow-plain part of LowerStepsFilter
    private func isLabel(_ code: Source, _ i: Int) -> Bool {
        guard code.at(i + 1).at(":"), !code.hasSpaceBefore(i + 1), let open = code.enclosing(i, 0..<i) else { return false }
        return code.at(open).at("(")
    }

    // cup: allow-plain part of LowerStepsFilter
    private mutating func help(_ file: SourceFile, _ i: Int, _ name: String, _ units: [SourceIndex.Unit]) throws {
        if ModuleParts.taken.contains(name) || name.hasPrefix("cup") || name == module {
            throw Refusal(file, i, "`\(name)` is a name of the module too. Give it another name")
        }
        if let before = names[name] {
            if before == units.map(\.id) { return }
            throw Refusal(
                file, i, "`\(name)` is not the same in two files, and the module is one file. Give one another name")
        }
        names[name] = units.map(\.id)
        for unit in units {
            if unit.isStep { throw Refusal(file, i, "a step that uses another step is not compiled. Nest a pipeline") }
            if unit.isVariable || unit.type.flatMap({ index.staticState(unit.file, $0) }) != nil {
                throw Refusal(file, i, "`\(name)` is a variable of the program. Use a constant")
            }
            if unit.file.code.path != units[0].file.code.path {
                throw Refusal(file, i, "`\(name)` is declared in two files")
            }
            // "let a = 1, b = 2" is one declaration with two names.
            if !written.insert(unit.id).inserted { continue }
            use(unit.file)
            let isType = unit.type != nil || unit.file.file.members.aliases.contains { $0.name == name }
            helpers.append(try declaration(unit, isStatic: !isType))
            if unit.type != nil { for one in index.extensions(of: name, from: unit.file) { try extend(one) } }
        }
    }

    // cup: allow-plain part of LowerStepsFilter
    private mutating func extend(_ unit: SourceIndex.Unit) throws {
        let type = unit.type!
        if index.units(type.name, from: unit.file).contains(where: \.isStep) || !written.insert(unit.id).inserted { return }
        use(unit.file)
        let code = unit.file.code
        try unit.file.noConditions(unit.all)
        try noOperators(unit.file, unit.all)
        if let one = index.staticState(unit.file, type) {
            throw Refusal(unit.file, one.nameAt, "`\(one.name)` is a variable of the program. Use a constant")
        }
        for (name, at) in type.functions.map({ ($0.name + $0.parameters.map { code.line($0.type) }.description, $0.nameAt) })
            + type.variables.map({ ($0.name, $0.nameAt) })
        {
            let other = members.updateValue(code.path, forKey: "\(type.name).\(name)")
            if let other, other != code.path {
                throw Refusal(unit.file, at, "two files add the same member to `\(type.name)`, and the module is one file")
            }
        }
        var rewrite = Rewrite(unit.file, unit.all)
        // One that adds a protocol has no "private" of its own.
        let isPlain = type.supertypes.isEmpty
        let shown = unit.all.filter {
            code.at($0).at("public", "internal", "package", "private", "fileprivate") && !code.at($0 + 1).at("(")
        }
        for i in shown where i < type.nameAt || isPlain { rewrite.putUpTo(i..<i + 1, "") }
        if isPlain { rewrite.before(afterAttributes(unit.file, unit.all.lowerBound), "fileprivate ") }
        // A name that the extension gives to a value of its own.
        let own = Locals(code).names(unit.all)
        for i in unit.all where code.at(i).isWord && !rewrite.has(i) && !own.contains(code.at(i).text) {
            try look(unit.file, i, &rewrite, outside: true)
        }
        extensions.append(try rewrite.text())
    }

    // cup: allow-plain part of LowerStepsFilter
    private mutating func declaration(_ unit: SourceIndex.Unit, isStatic: Bool) throws -> String {
        var rewrite = Rewrite(unit.file, unit.all)
        let code = unit.file.code
        try unit.file.noConditions(unit.all)
        try noOperators(unit.file, unit.all)
        ModuleParts.makePrivate(&rewrite, unit.file, unit.all, isStatic: isStatic)
        for i in unit.all where code.at(i).isWord && !rewrite.has(i) { try look(unit.file, i, &rewrite) }
        return try rewrite.text()
    }

    /// The code of an argument of a step, with the constants that it uses.
    // cup: allow-plain part of LowerStepsFilter
    mutating func argument(_ use: StepUse, _ code: String) throws -> String {
        let file = SourceFile(try Tokenizer.read("(an argument)", code), home: use.madeIn.code.path)
        let all = 0..<file.code.tokens.count - 1
        var rewrite = Rewrite(file, all)
        for i in all where file.code.at(i).isWord { try look(file, i, &rewrite) }
        return try rewrite.text()
    }

    private func afterAttributes(_ file: SourceFile, _ first: Int) -> Int { ModuleParts.afterAttributes(file, first) }

    // cup: allow-plain part of LowerStepsFilter
    private static func afterAttributes(_ file: SourceFile, _ first: Int) -> Int {
        var i = first
        while file.code.at(i).at("@") { i = file.scanner.afterAnnotation(i) }
        return i
    }

    private static let keywords: Set<String> = [
        "struct", "class", "enum", "protocol", "actor", "func", "let", "var", "typealias",
    ]

    /// "public struct X" becomes "fileprivate struct X".
    // cup: allow-plain part of LowerStepsFilter
    static func makePrivate(_ rewrite: inout Rewrite, _ file: SourceFile, _ all: Range<Int>, isStatic: Bool = false) {
        let first = afterAttributes(file, all.lowerBound)
        let keyword = all.first { $0 >= first && file.code.at($0).at(keywords) } ?? first
        let text = "fileprivate" + (isStatic ? " static" : "")
        let shown = (first..<keyword).first {
            file.code.at($0).at("public", "open", "package", "internal", "private", "fileprivate")
        }
        if let shown { rewrite.put(shown..<shown + 1, text) } else { rewrite.before(first, text + " ") }
    }
}
