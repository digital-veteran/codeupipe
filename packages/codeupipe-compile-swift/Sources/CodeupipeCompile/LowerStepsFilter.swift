// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax

/// Writes each step as a type on plain data. Two uses of a step with the same keys share a type.
///
/// Reads sources, plan and keys. Writes declarations, extensions and imports, and the lowered code of the plan.
struct LowerStepsFilter: FilterOf {
    func call(_ run: inout CompileRun) throws {
        let index = SourceIndex(files: run.sources)
        var parts = ModuleParts(index: index, module: run.name)
        var names: Set<String> = [run.dataName, run.name]
        /// The name of a type that is written, by its code under the name that it has in the files.
        var written: [String: String] = [:]
        var steps: [String] = []
        let keys = run.keys
        let data = run.dataName

        run.plan = try run.plan.mapUses { use in
            let type = use.type.name
            var rewriter = StepRewriter(index: index, use: use, keys: keys, parts: parts, data: data)
            let same = try rewriter.rewrite(type)
            if written[same] == nil {
                let name = names.contains(type) ? (2...).lazy.map { "\(type)_\($0)" }.first { !names.contains($0) }! : type
                names.insert(name)
                written[same] = name
                steps.append(try rewriter.rewrite(name))
            }
            parts = rewriter.parts
            var lowered = use
            let arguments = try use.arguments.map { argument in
                (argument.label.isEmpty ? "" : "\(argument.label): ") + (try parts.argument(use, argument.code))
            }
            lowered.lowered = "\(written[same]!)(\(arguments.joined(separator: ", ")))"
            return lowered
        }
        if let taken = names.sorted().first(where: parts.isHelper) {
            throw Refusal("`\(taken)` is a name of the module too. Give it another name")
        }
        run.declarations = parts.helpers + steps
        run.extensions = parts.extensions
        run.imports = parts.imports()
    }
}
