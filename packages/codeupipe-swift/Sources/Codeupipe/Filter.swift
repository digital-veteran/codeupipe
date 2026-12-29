// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A Filter changes the data. It gets the data of the run, and writes into it.
///
///     struct DiscountFilter: Filter {
///         let rate: Double
///
///         func call(_ payload: inout Payload) {
///             let price = payload.get("price")?.number ?? 0
///             payload.insert("price", price * (1 - rate))
///         }
///     }
///
/// An error that it throws stops the run.
public protocol FilterOf<Carried>: Sendable {
    associatedtype Carried
    func call(_ payload: inout Carried) throws
}

/// FilterOf a ``Payload``.
public protocol Filter: FilterOf where Carried == Payload {}
