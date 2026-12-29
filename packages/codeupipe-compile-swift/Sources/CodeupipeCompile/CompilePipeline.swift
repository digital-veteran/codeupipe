// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// The compiler, as a codeupipe pipeline.
public final class CompilePipeline: PipelineOf<CompileRun>, @unchecked Sendable {
    public override init() {
        super.init()
        addFilter(ReadSourcesFilter())  // paths to tokens and declarations
        addFilter(ResolvePipelineFilter())  // the steps of the pipeline
        addFilter(TypeKeysFilter())  // the keys of the data, and their types
        addFilter(LowerStepsFilter())  // the steps as types on plain data
        addFilter(EmitModuleFilter())  // the text of the module
    }
}
