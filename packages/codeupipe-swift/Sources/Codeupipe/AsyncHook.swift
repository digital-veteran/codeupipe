// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A Hook that waits. A pipeline with one runs with `runAsync`.
public protocol AsyncHookOf<Carried>: Sendable {
    associatedtype Carried
    func before(_ step: String, _ payload: Carried) async throws
    func after(_ step: String, _ payload: Carried) async throws
    func onError(_ step: String, _ error: any Error, _ payload: Carried) async throws
}

extension AsyncHookOf {
    public func before(_ step: String, _ payload: Carried) async {}
    public func after(_ step: String, _ payload: Carried) async {}
    public func onError(_ step: String, _ error: any Error, _ payload: Carried) async {}
}

/// AsyncHookOf a ``Payload``.
public protocol AsyncHook: AsyncHookOf where Carried == Payload {}
