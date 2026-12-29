// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax

/// A step as the pipeline makes it: AtLeastPredicate(key: "qty", minimum: 10).
struct StepUse: Sendable {
    /// The argument of a step: its label, or "", and its code.
    struct Argument: Sendable {
        let label: String
        let code: String

        var text: String { label.isEmpty ? code : "\(label): \(code)" }
    }

    let file: SourceFile
    let type: TypeDeclaration
    let arguments: [Argument]
    /// The place where it is made.
    let madeIn: SourceFile
    let madeAt: Int
    /// The code that makes it in the module (LowerStepsFilter).
    var lowered = ""

    /// The effects of its methods with one of the names: "async", "throws".
    func effects(_ names: String...) -> Set<String> {
        Set(type.functions.filter { names.contains($0.name) }.flatMap(\.effects))
    }
}

/// KeyPredicate("price", .number). The type is "any" for a key that is only there.
struct KeyAsk: Sendable {
    let key: String
    let type: String
}

/// A step of a pipeline.
struct PlannedStep: Sendable {
    enum Work: Sendable {
        case filter(StepUse)
        case valve(StepUse, StepUse)
        case keyValve(KeyAsk, StepUse)
        case tap(StepUse)
        case nested(PipelinePlan)
    }

    let label: String
    var work: Work
}

struct PipelinePlan: Sendable {
    let name: String
    var steps: [PlannedStep]
    var hooks: [StepUse]
    /// A step or a Hook is an AsyncFilter, an AsyncTap or an AsyncHook, also in a nested pipeline.
    var waits = false

    /// Each step and predicate in the order of the run, with those of the nested pipelines, and then the Hooks.
    // cup: allow-plain the steps of the plan, for the Filters
    var uses: [StepUse] {
        steps.flatMap { step -> [StepUse] in
            switch step.work {
            case .filter(let one), .keyValve(_, let one), .tap(let one): [one]
            case .valve(let predicate, let filter): [predicate, filter]
            case .nested(let inner): inner.uses
            }
        } + hooks
    }

    var asks: [KeyAsk] {
        steps.flatMap { step -> [KeyAsk] in
            switch step.work {
            case .keyValve(let ask, _): [ask]
            case .nested(let inner): inner.asks
            default: []
            }
        }
    }

    /// The plan with each use changed.
    // cup: allow-plain a map over the steps of the plan, for LowerStepsFilter
    func mapUses(_ change: (StepUse) throws -> StepUse) rethrows -> PipelinePlan {
        var out = self
        for i in steps.indices {
            out.steps[i].work =
                switch steps[i].work {
                case .filter(let one): .filter(try change(one))
                case .valve(let predicate, let filter): .valve(try change(predicate), try change(filter))
                case .keyValve(let ask, let filter): .keyValve(ask, try change(filter))
                case .tap(let one): .tap(try change(one))
                case .nested(let inner): .nested(try inner.mapUses(change))
                }
        }
        out.hooks = try hooks.map(change)
        return out
    }
}
