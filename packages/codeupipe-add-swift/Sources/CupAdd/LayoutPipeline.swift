// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// "codeupipe add --layout FILE": the components of a layout. The whole layout is checked before a file is written.
public final class LayoutPipeline: PipelineOf<AddRun>, @unchecked Sendable {
    public override init() {
        super.init()
        addFilter(ParseLayoutArgumentsFilter())
        addFilter(ReadLayoutFilter())
        addFilter(CheckLayoutFilter())
        addFilter(ReadManifestFilter())
        addFilter(NameComponentsFilter())
        addFilter(ResolveStepsFilter())
        addFilter(RenderFilesFilter())
        addFilter(WriteFilesFilter())
        addFilter(StalePipelinesFilter())
    }
}
