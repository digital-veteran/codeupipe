// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A Tap reads the data as it goes by. It cannot change it. An error that it throws is kept in State, and the run goes on.
public protocol TapOf<Carried>: Sendable {
    associatedtype Carried
    func observe(_ payload: Carried) throws
}

/// TapOf a ``Payload``.
public protocol Tap: TapOf where Carried == Payload {}
