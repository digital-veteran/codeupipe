// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax

/// Finds the pipeline and its steps, from the calls in its init.
///
/// Reads sources and pipeline. Writes plan.
struct ResolvePipelineFilter: FilterOf {
    func call(_ run: inout CompileRun) throws {
        let first = run.name.unicodeScalars.first?.properties.isAlphabetic == true
        let isName =
            first
            && run.name.unicodeScalars.allSatisfy {
                $0 == "_" || $0.properties.isAlphabetic || $0.properties.numericType != nil
            }
        if !isName || Keys.words.contains(run.name) || ModuleParts.taken.contains(run.name) {
            throw Refusal("`\(run.name)` cannot be the name of the module. Give another one with --name")
        }
        run.plan = try PipelineReader(index: SourceIndex(files: run.sources)).pipeline(run.pipeline, nil, [])
    }
}
