// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.PipelineData

/** What the pipeline of the compiler carries from step to step. */
data class CompileRun(
    /** The files, or directories, of the pipeline and its steps. */
    var paths: List<String> = emptyList(),
    /** The class of the pipeline. */
    var pipeline: String = "",
    /** The package of the module. */
    var packageName: String = "",
    /** ReadSourcesFilter. */
    var sources: List<SourceFile> = emptyList(),
    /** ResolvePipelineFilter. */
    var plan: PipelinePlan = PipelinePlan("", emptyList(), emptyList()),
    /** TypeKeysFilter. */
    var keys: Keys = Keys(),
    /** LowerStepsFilter: the constants, functions and types that the steps use, then the classes of the steps. */
    var declarations: List<String> = emptyList(),
    var imports: List<String> = emptyList(),
    /** EmitModuleFilter. */
    var module: String = "",
) : PipelineData<CompileRun> {
    /** "PricingData" for PricingPipeline. */
    val dataName: String get() = pipeline.removeSuffix("Pipeline") + "Data"

    override fun copy(): CompileRun = copy(paths = paths)
}
