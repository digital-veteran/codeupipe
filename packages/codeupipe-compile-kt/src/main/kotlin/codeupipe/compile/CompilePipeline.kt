// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.PipelineOf

/** The compiler, as a codeupipe pipeline. */
class CompilePipeline : PipelineOf<CompileRun>() {
    init {
        addFilter(ReadSourcesFilter()) // paths to tokens and declarations
        addFilter(ResolvePipelineFilter()) // the steps of the pipeline
        addFilter(TypeKeysFilter()) // the keys of the data, and their types
        addFilter(LowerStepsFilter()) // the steps as classes on plain data
        addFilter(EmitModuleFilter()) // the text of the module
    }
}
