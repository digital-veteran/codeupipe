// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.PipelineData

/** A step of a pipeline of a layout, as the file has it: a name, or "valve: [Predicate, Filter]". */
data class LayoutStep(val name: String? = null, val predicate: String = "", val filter: String = "")

/** A call of a pipeline: addFilter, and the class names in it, in order. */
data class StepCall(val method: String, val types: List<String>)

data class Component(
    val kind: String,
    val name: String,
    val description: String = "",
    /** Only for a pipeline of a layout. */
    val steps: List<LayoutStep> = emptyList(),
    val hooks: List<String> = emptyList(),
    /** NameComponentsFilter: "DiscountFilter", "pricing", and the paths of its two files. */
    val typeName: String = "",
    val packageName: String = "",
    val componentPath: String = "",
    val testPath: String = "",
    /** ResolveStepsFilter. */
    val calls: List<StepCall> = emptyList(),
    /** RenderFilesFilter. */
    val componentText: String = "",
    val testText: String = "",
)

/** What the pipelines of the command carry from step to step. */
data class AddRun(
    /** The directory of the project. */
    var root: String = ".",
    /** The arguments after "add". */
    var args: List<String> = emptyList(),
    var layoutPath: String = "",
    var layout: Map<String, Any?> = emptyMap(),
    /** The directory of the components, relative to the root. */
    var directory: String = "src/main/kotlin",
    var components: List<Component> = emptyList(),
    /** The files that the run made, kept, and kept with other steps than those of the layout. */
    var written: List<String> = emptyList(),
    var kept: List<String> = emptyList(),
    var stale: List<String> = emptyList(),
) : PipelineData<AddRun> {
    override fun copy(): AddRun = copy(root = root)
}
