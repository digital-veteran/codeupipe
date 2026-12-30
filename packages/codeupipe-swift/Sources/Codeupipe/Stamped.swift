/// Data that keeps lineage: the Pipeline gives it the label of each step, when lineage is on.
public protocol Stamped: Sendable {
    mutating func stamp(_ label: String)
}
