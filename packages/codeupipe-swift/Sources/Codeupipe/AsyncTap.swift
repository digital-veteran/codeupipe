// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A Tap that waits. A pipeline with one runs with `runAsync`.
public protocol AsyncTapOf<Carried>: Sendable {
    associatedtype Carried
    func observe(_ payload: Carried) async throws
}

/// AsyncTapOf a ``Payload``.
public protocol AsyncTap: AsyncTapOf where Carried == Payload {}
