// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.PipelineOf

/** "codeupipe add <kind> <name>": one component and its test. */
class AddPipeline : PipelineOf<AddRun>() {
    init {
        addFilter(ParseArgumentsFilter())
        addFilter(NameComponentsFilter())
        addFilter(RefuseExistingFilter())
        addFilter(RenderFilesFilter())
        addFilter(WriteFilesFilter())
    }
}
