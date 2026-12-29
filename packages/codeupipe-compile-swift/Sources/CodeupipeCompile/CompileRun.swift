// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// What the pipeline of the compiler carries from step to step.
public struct CompileRun: Sendable {
    /// The files, or directories, of the pipeline and its steps.
    let paths: [String]
    /// The class of the pipeline.
    let pipeline: String
    /// The name of the enum that the module is: "Pricing" for PricingPipeline.
    let name: String
    /// ReadSourcesFilter.
    var sources: [SourceFile] = []
    /// ResolvePipelineFilter.
    var plan = PipelinePlan(name: "", steps: [], hooks: [])
    /// TypeKeysFilter.
    var keys = Keys()
    /// LowerStepsFilter: the constants, functions and types that the steps use, then the steps.
    var declarations: [String] = []
    /// The extensions that the steps use. Swift has them only at the top level of a file.
    var extensions: [String] = []
    var imports: [String] = []
    /// EmitModuleFilter.
    public internal(set) var module = ""

    public init(paths: [String], pipeline: String, name: String? = nil) {
        self.paths = paths
        self.pipeline = pipeline
        let short = pipeline.hasSuffix("Pipeline") ? String(pipeline.dropLast("Pipeline".count)) : pipeline
        self.name = name ?? (short.isEmpty ? "Compiled" : short)
    }

    /// "PricingData" for Pricing.
    var dataName: String { name + "Data" }
}
