// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.PipelineOf

/** "codeupipe add --layout FILE": the components of a layout. The whole layout is checked before a file is written. */
class LayoutPipeline : PipelineOf<AddRun>() {
    init {
        addFilter(ParseLayoutArgumentsFilter())
        addFilter(ReadLayoutFilter())
        addFilter(CheckLayoutFilter())
        addFilter(NameComponentsFilter())
        addFilter(ResolveStepsFilter())
        addFilter(RenderFilesFilter())
        addFilter(WriteFilesFilter())
        addFilter(StalePipelinesFilter())
    }
}
