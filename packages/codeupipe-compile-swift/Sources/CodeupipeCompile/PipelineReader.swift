// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// Reads the init of a pipeline class: the calls that add its steps.
struct PipelineReader {
    private let index: SourceIndex
    /// The values of "let step = DiscountFilter(rate: 0.1)" in the init.
    private var names: [String: Range<Int>] = [:]

    init(index: SourceIndex) { self.index = index }

    /// The type and the arguments of T(..).
    private struct Made {
        let type: String
        let arguments: [Range<Int>]
        let at: Int
    }

    private static let onlyAdds = "the init of a pipeline only adds steps"

    // cup: allow-plain part of ResolvePipelineFilter: it reads one pipeline
    func pipeline(_ name: String, _ usedAt: (SourceFile, Int)?, _ path: [String]) throws -> PipelinePlan {
        let refusal = { (message: String) in usedAt.map { Refusal($0.0, $0.1, message) } ?? Refusal(message) }
        if path.contains(name) { throw refusal("`\(name)` is nested in itself") }
        guard let (file, type) = try index.type(name, from: usedAt?.0) else {
            throw refusal("`\(name)` has no source in the paths. Give the file of the pipeline and of each step")
        }
        guard let role = file.code.role(of: type), role.name == "Pipeline" else {
            throw Refusal(file, type.nameAt, "`\(name)` is not a codeupipe Pipeline")
        }
        try file.noConditions(type.all, strict: true)
        if role.ofOwnData { throw Refusal(file, type.nameAt, "only a pipeline that carries a Payload is compiled") }
        if let one = index.extensions(of: name, from: file).first {
            throw Refusal(one.file, one.type!.nameAt, "an extension of a pipeline is not compiled")
        }
        if let one = type.variables.first {
            throw Refusal(file, one.nameAt, "a pipeline with members is not compiled. Keep the data in the Payload")
        }
        if let one = (type.functions.map(\.nameAt) + type.types.map(\.nameAt)).first {
            throw Refusal(file, one, "a pipeline only adds steps, in its init")
        }
        if type.initializers.contains(where: { !$0.parameters.isEmpty }) || type.initializers.count > 1 {
            throw Refusal(
                file, type.initializers[0].nameAt, "a pipeline with settings is not compiled. Write them in its init")
        }
        var reader = PipelineReader(index: index)
        var plan = PipelinePlan(name: name, steps: [], hooks: [])
        for body in type.initializers.compactMap(\.body) {
            var i = body.lowerBound
            while i < body.upperBound {
                let end = file.scanner.afterExpression(i, body.upperBound)
                if end > i { try reader.statement(file, i..<end, &plan, path + [name]) }
                i = end == i || file.code.at(end).at(";") ? end + 1 : end
            }
        }
        return plan
    }

    // cup: allow-plain part of ResolvePipelineFilter: it reads one statement of an init
    private mutating func statement(_ file: SourceFile, _ all: Range<Int>, _ plan: inout PipelinePlan, _ path: [String])
        throws
    {
        let code = file.code
        let refusal = { (message: String) in Refusal(file, all.lowerBound, message) }
        if code.line(all) == "super.init()" { return }
        var first = all.lowerBound
        if code.at(first).at("let") {
            // let step = DiscountFilter(rate: 0.1)
            guard let equals = all.first(where: { code.at($0).at("=") }), code.at(first + 1).isWord else {
                throw refusal(PipelineReader.onlyAdds)
            }
            names[code.at(first + 1).text] = equals + 1..<all.upperBound
            return
        }
        if code.at(first).at("self") && code.at(first + 1).at(".") { first += 2 }
        guard code.at(first + 1).at("("), code.after(first + 1) == all.upperBound else {
            throw refusal(PipelineReader.onlyAdds)
        }
        let given = file.scanner.split(first + 2..<code.pair(first + 1))
        let method = code.at(first).text
        if method == "observe" {
            // Timing is a choice of the caller of the module.
            if given.contains(where: { code.at($0.lowerBound).at("lineage") && !code.at($0.upperBound - 1).at("false") }) {
                throw refusal("lineage is not compiled: plain data has none. Turn it off, or run the pipeline itself")
            }
            return
        }
        guard given.count == (method == "addValve" ? 2 : 1) else { throw refusal(PipelineReader.onlyAdds) }
        switch method {
        case "useHook":
            if path.count > 1 { throw refusal("a Hook on a nested pipeline is not compiled. Add it to the outer pipeline") }
            plan.hooks.append(try step(file, made(file, given[0]), "Hook", &plan))
        case "addValve":
            let predicate = try made(file, given[0])
            let filter = try step(file, made(file, given[1]), "Filter", &plan)
            if predicate.type == "KeyPredicate", index.units("KeyPredicate", from: file).isEmpty {
                add(&plan, filter.type.name, .keyValve(try ask(file, predicate), filter))
            } else {
                add(&plan, filter.type.name, .valve(try step(file, predicate, "Predicate", &plan), filter))
            }
        case "addPipeline":
            let inner = try nested(file, given[0], path)
            plan.waits = plan.waits || inner.waits
            add(&plan, inner.name, .nested(inner))
        case "addFilter":
            let use = try step(file, made(file, given[0]), "Filter", &plan)
            add(&plan, use.type.name, .filter(use))
        case "addTap":
            let use = try step(file, made(file, given[0]), "Tap", &plan)
            add(&plan, use.type.name, .tap(use))
        default: throw refusal(PipelineReader.onlyAdds)
        }
    }

    /// The second use of a label is "AddFilter#2".
    private func add(_ plan: inout PipelinePlan, _ name: String, _ work: PlannedStep.Work) {
        let count = plan.steps.filter { $0.label.prefix { $0 != "#" } == name }.count
        plan.steps.append(PlannedStep(label: count == 0 ? name : "\(name)#\(count + 1)", work: work))
    }

    // cup: allow-plain part of ResolvePipelineFilter
    private func nested(_ file: SourceFile, _ given: Range<Int>, _ path: [String]) throws -> PipelinePlan {
        let made = try made(file, given)
        if made.type == "Pipeline" {
            throw Refusal(file, made.at, "a plain Pipeline is not compiled as a step. Nest a named pipeline")
        }
        if !made.arguments.isEmpty { throw Refusal(file, made.at, "a pipeline with settings is not compiled") }
        return try pipeline(made.type, (file, made.at), path)
    }

    // cup: allow-plain part of ResolvePipelineFilter
    private func made(_ file: SourceFile, _ value: Range<Int>, _ depth: Int = 0) throws -> Made {
        let code = file.code
        let wrong = Refusal(file, value.lowerBound, "make each step as T(..), with its settings as literals")
        if depth > 8 || value.isEmpty { throw wrong }
        var i = value.lowerBound
        if value.count == 1, let local = names[code.at(i).text] { return try made(file, local, depth + 1) }
        if index.isModule(file, i) { i += 2 }
        guard code.at(i).isWord, code.at(i + 1).at("("), code.after(i + 1) == value.upperBound else { throw wrong }
        return Made(type: code.at(i).text, arguments: file.scanner.split(i + 2..<code.pair(i + 1)), at: i)
    }

    // cup: allow-plain part of ResolvePipelineFilter
    private func step(_ file: SourceFile, _ made: Made, _ role: String, _ plan: inout PipelinePlan) throws -> StepUse {
        guard let (there, type) = try index.type(made.type, from: file) else {
            // T() of a function is a step that only a run of the code can know.
            if !index.units(made.type, from: file).isEmpty {
                throw Refusal(file, made.at, "make each step as T(..), with its settings as literals")
            }
            throw Refusal(file, made.at, "`\(made.type)` has no source in the paths. Give the file of each step")
        }
        if let one = index.extensions(of: type.name, from: there).first {
            throw Refusal(one.file, one.type!.nameAt, "a step with an extension is not compiled. Write it in the type")
        }
        guard let given = there.code.role(of: type), given.name == role else {
            throw Refusal(file, made.at, "`\(made.type)` is not a codeupipe \(role)")
        }
        if given.ofOwnData { throw Refusal(file, made.at, "only a step for a Payload is compiled") }
        if type.isGeneric { throw Refusal(file, made.at, "a step with type parameters is not compiled") }
        plan.waits = plan.waits || given.waits
        return StepUse(
            file: there, type: type, arguments: try made.arguments.map { try argument(file, $0) }, madeIn: file,
            madeAt: made.at)
    }

    private func argument(_ file: SourceFile, _ range: Range<Int>) throws -> StepUse.Argument {
        let isNamed = range.count > 2 && file.code.at(range.lowerBound + 1).at(":")
        let label = isNamed ? file.code.at(range.lowerBound).text : ""
        return StepUse.Argument(label: label, code: try setting(file, range.dropFirst(isNamed ? 2 : 0)))
    }

    /// The code of a setting, which can use literals and constants.
    // cup: allow-plain part of ResolvePipelineFilter
    private func setting(_ file: SourceFile, _ range: Range<Int>) throws -> String {
        let code = file.code
        var out = ""
        for i in range {
            let token = code.at(i)
            if i > range.lowerBound && code.hasSpaceBefore(i) { out += " " }
            if token.isWord, let local = names[token.text] {
                out += "(\(try setting(file, local)))"
                continue
            }
            let isValueEnd = i > range.lowerBound && (code.at(i - 1).kind != .symbol || code.at(i - 1).at(")", "]", "!"))
            let isWrongSymbol =
                token.at("{", "\\(", "?.", "&", "\\")
                || (token.at("[", "(") && isValueEnd && !(token.at("(") && isMade(file, i - 1)))
            if isWrongSymbol || (token.isWord && !isKnown(file, i)) {
                throw Refusal(file, i, "write each setting of a step as a literal, or as a constant of the files")
            }
            out += token.text
        }
        return out
    }

    /// The word can come before "(": a type of the files, or ".number".
    private func isMade(_ file: SourceFile, _ i: Int) -> Bool {
        let name = file.code.at(i).text
        return PipelineReader.literals.contains(name) || (index.units(name, from: file).contains { $0.type != nil })
            || file.code.at(i - 1).at(".")
    }

    // cup: allow-plain part of ResolvePipelineFilter
    private func isKnown(_ file: SourceFile, _ i: Int) -> Bool {
        let code = file.code
        let name = code.at(i).text
        if code.at(i - 1).at(".") {
            // ".gold", "Tier.gold", "Keys.total", "Shop.TOTAL", ".number(1)"
            let isOfType = code.at(i - 2).isWord && !code.hasSpaceBefore(i - 1)
            if isOfType && index.isModule(file, i - 2) { return !index.units(name, from: file).isEmpty || name == "Value" }
            return PipelineReader.literals.contains(name) || isCase(name)
                || index.files.contains {
                    $0.file.types.contains {
                        $0.variables.contains { $0.name == name && $0.isConstant && $0.modifiers.contains("static") }
                    }
                }
        }
        if code.at(i + 1).at(":") { return true }  // A label, or a key of a literal.
        return PipelineReader.literals.contains(name) || index.isModule(file, i)
            || index.units(name, from: file).contains {
                $0.type != nil || $0.file.file.variables.contains { $0.name == name }
            }
    }

    private func isCase(_ name: String) -> Bool {
        index.files.contains { file in
            file.file.types.contains { type in
                type.keyword == "enum"
                    && file.code.outside(type.body).contains {
                        file.code.at($0).at(name) && file.code.at($0 - 1).at("case", ",")
                    }
            }
        }
    }

    private static let literals: Set<String> = [
        "true", "false", "nil", "null", "bool", "number", "string", "list", "map", "Double", "Int", "String", "Bool",
        "Value",
    ]

    // cup: allow-plain part of ResolvePipelineFilter
    private func ask(_ file: SourceFile, _ made: Made) throws -> KeyAsk {
        let code = file.code
        guard let place = made.arguments.first,
            let key = try index.text(in: file, names[code.at(place.lowerBound).text] ?? place)
        else {
            throw Refusal(file, made.at, "the key of a KeyPredicate is not text in the code")
        }
        let type = made.arguments.count > 1 ? code.at(made.arguments[1].upperBound - 1).text : "any"
        guard ["any", "null", "bool", "number", "string", "list", "map"].contains(type) else {
            throw Refusal(file, made.at, "the type of a KeyPredicate is not a KeyType")
        }
        return KeyAsk(key: key, type: type)
    }
}
