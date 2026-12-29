// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A Predicate answers a yes-or-no question about the data. A Valve joins it to a Filter.
public protocol PredicateOf<Carried>: Sendable {
    associatedtype Carried
    func test(_ payload: Carried) throws -> Bool
}

/// PredicateOf a ``Payload``.
public protocol Predicate: PredicateOf where Carried == Payload {}
