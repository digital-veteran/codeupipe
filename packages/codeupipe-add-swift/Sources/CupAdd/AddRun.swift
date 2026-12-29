// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// A step of a pipeline of a layout, as the file has it.
enum LayoutStep: Sendable {
    case name(String)
    /// valve: [Predicate, Filter]
    case valve(String, String)
}

/// A call of a pipeline: addFilter, and the type names in it, in order.
struct StepCall: Equatable, Sendable {
    let method: String
    let types: [String]
}

struct Component: Sendable {
    let kind: String
    let name: String
    var description = ""
    /// Only for a pipeline of a layout.
    var steps: [LayoutStep] = []
    var hooks: [String] = []
    /// NameComponentsFilter: "DiscountFilter", "Pricing", and the paths of its two files.
    var typeName = ""
    var module = ""
    var componentPath = ""
    var testPath = ""
    /// ResolveStepsFilter.
    var calls: [StepCall] = []
    /// RenderFilesFilter.
    var componentText = ""
    var testText = ""
}

/// What the pipelines of the command carry from step to step.
public struct AddRun: Sendable {
    /// The directory of the project.
    let root: String
    /// The arguments after "add".
    let args: [String]
    var layoutPath = ""
    var layout: [String: Value] = [:]
    /// The directory of the components, relative to the root. Empty for that of the first target.
    var directory = ""
    /// The targets of Package.swift (ReadManifestFilter).
    var targets: [Target] = []
    var components: [Component] = []
    /// The files that the run made, kept, and kept with other steps than those of the layout.
    public internal(set) var written: [String] = []
    public internal(set) var kept: [String] = []
    public internal(set) var stale: [String] = []

    public init(root: String = ".", args: [String]) {
        self.root = root
        self.args = args
    }

    func path(_ relative: String) -> String { relative.hasPrefix("/") ? relative : root + "/" + relative }
}
