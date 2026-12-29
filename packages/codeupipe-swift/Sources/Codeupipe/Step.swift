// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// What a step does.
enum Work<P: Sendable>: Sendable {
    case filter(any FilterOf<P>)
    case asyncFilter(any AsyncFilterOf<P>)
    case valve(any PredicateOf<P>, any FilterOf<P>)
    case asyncValve(any PredicateOf<P>, any AsyncFilterOf<P>)
    case tap(any TapOf<P>)
    case asyncTap(any AsyncTapOf<P>)
    case nested(PipelineOf<P>)
}

struct Step<P: Sendable>: Sendable {
    let label: String
    let work: Work<P>
}

enum Watcher<P: Sendable>: Sendable {
    case sync(any HookOf<P>)
    case async(any AsyncHookOf<P>)
}

/// The label of a step is the name of its type, with no module and no type arguments: "DiscountFilter".
func labelOf(_ step: Any) -> String {
    String(String(describing: type(of: step)).prefix { $0 != "<" })
}
