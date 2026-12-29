// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax

/// Finds the keys that the steps name, and the type of each: that of the values that the steps write and read, when it is
/// one type.
///
/// Reads sources and plan. Writes keys.
struct TypeKeysFilter: FilterOf {
    func call(_ run: inout CompileRun) throws {
        let index = SourceIndex(files: run.sources)
        var parts = ModuleParts(index: index, module: run.name)
        for use in run.plan.uses {
            var rewriter = StepRewriter(index: index, use: use, keys: run.keys, parts: parts, data: run.dataName)
            _ = try rewriter.rewrite(use.type.name)
            run.keys = rewriter.keys
            parts = rewriter.parts
        }
        for ask in run.plan.asks {
            let key = run.keys.at(ask.key)
            // A question about a type says that the key can have another: it does not type a key by itself.
            if ask.type != "any" && key.kind.accessor != ask.type { run.keys.see(ask.key, .any) }
        }
    }
}
