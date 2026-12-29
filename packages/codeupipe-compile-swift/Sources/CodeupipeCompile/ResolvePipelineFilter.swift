// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import CodeupipeSyntax

/// Finds the pipeline and its steps, from the calls in its init.
///
/// Reads sources and pipeline. Writes plan.
struct ResolvePipelineFilter: FilterOf {
    func call(_ run: inout CompileRun) throws {
        run.plan = try PipelineReader(index: SourceIndex(files: run.sources)).pipeline(run.pipeline, nil, [])
    }
}
