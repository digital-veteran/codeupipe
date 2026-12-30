import Codeupipe

/// "codeupipe add <kind> <name>": one component and its test.
public final class AddPipeline: PipelineOf<AddRun>, @unchecked Sendable {
    public override init() {
        super.init()
        addFilter(ParseArgumentsFilter())
        addFilter(ReadManifestFilter())
        addFilter(NameComponentsFilter())
        addFilter(RefuseExistingFilter())
        addFilter(RenderFilesFilter())
        addFilter(WriteFilesFilter())
    }
}
