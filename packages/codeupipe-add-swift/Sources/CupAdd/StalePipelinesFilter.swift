// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax
import Foundation

/// Finds the pipeline files that were kept, and whose steps are not those of the layout. A step is its call and the type names
/// in it, in order: the arguments and the comments do not count.
///
/// Reads root, components and kept. Writes stale.
struct StalePipelinesFilter: FilterOf {
    func call(_ run: inout AddRun) {
        for component in run.components where component.kind == "pipeline" && run.kept.contains(component.componentPath) {
            let text = try? String(contentsOfFile: run.path(component.componentPath), encoding: .utf8)
            if !hasSteps(text ?? "", component.calls) { run.stale.append(component.componentPath) }
        }
    }

    func hasSteps(_ text: String, _ calls: [StepCall]) -> Bool {
        guard let code = try? Tokenizer.read("", text) else { return false }
        let methods: Set<String> = ["addFilter", "addValve", "addTap", "addPipeline", "useHook"]
        let found = code.tokens.indices.filter { code.at($0).at(methods) && code.at($0 + 1).at("(") }.map { i in
            // The type is the last name before "(" or "<".
            let types = Scanner(code).split(i + 2..<code.pair(i + 1)).map { part in
                code.at((part.first { code.at($0).at("(", "<") } ?? part.upperBound) - 1).text
            }
            return StepCall(method: code.at(i).text, types: types)
        }
        return found == calls
    }
}
