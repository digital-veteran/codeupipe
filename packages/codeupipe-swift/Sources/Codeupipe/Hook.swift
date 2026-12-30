// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
/// A Hook is told of the lifecycle of a run. Write the methods that you need. `step` is the label of the step, and "" for
/// the pipeline itself.
///
/// It is not told of a Tap. An error that it throws fails the step, and stops the run.
public protocol HookOf<Carried>: Sendable {
    associatedtype Carried
    func before(_ step: String, _ payload: Carried) throws
    func after(_ step: String, _ payload: Carried) throws
    func onError(_ step: String, _ error: any Error, _ payload: Carried) throws
}

extension HookOf {
    public func before(_ step: String, _ payload: Carried) {}
    public func after(_ step: String, _ payload: Carried) {}
    public func onError(_ step: String, _ error: any Error, _ payload: Carried) {}
}

/// HookOf a ``Payload``.
public protocol Hook: HookOf where Carried == Payload {}
