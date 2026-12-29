// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A Filter that waits. A pipeline with one runs with `runAsync`.
public protocol AsyncFilterOf<Carried>: Sendable {
    associatedtype Carried
    func call(_ payload: inout Carried) async throws
}

/// AsyncFilterOf a ``Payload``.
public protocol AsyncFilter: AsyncFilterOf where Carried == Payload {}
