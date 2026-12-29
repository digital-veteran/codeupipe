// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// Payload carries the data of a run: keys, which are strings, and values.
///
/// It is a struct, so an assignment makes a copy, and a write changes this one only:
///
///     var payload = Payload(["price": 100, "qty": 12])
///     payload.insert("price", 90)
public struct Payload: Stamped, Equatable, ExpressibleByDictionaryLiteral {
    private var data: [String: Value]

    /// The id of the run that this data is of. It is "" until it is set.
    public private(set) var traceId = ""

    /// The label of each step that ran, when lineage is on.
    public private(set) var lineage: [String] = []

    public init(_ data: [String: Value] = [:]) {
        self.data = data
    }

    public init(dictionaryLiteral elements: (String, Value)...) {
        data = Dictionary(elements, uniquingKeysWith: { _, last in last })
    }

    /// The value, or nil when the key is absent. A key can hold null, which is `Value.null` and not nil.
    public func get(_ key: String) -> Value? { data[key] }

    /// The value, or `fallback` when the key is absent.
    public func get(_ key: String, _ fallback: Value) -> Value { data[key] ?? fallback }

    /// The key is there, also with a null value.
    public func has(_ key: String) -> Bool { data[key] != nil }

    public mutating func insert(_ key: String, _ value: Value) { data[key] = value }

    public mutating func insert(_ key: String, _ value: some ValueConvertible) { data[key] = value.value }

    public mutating func remove(_ key: String) { data[key] = nil }

    /// Writes each key of `other` into this payload.
    public mutating func merge(_ other: Payload) { data.merge(other.data) { _, new in new } }

    /// The same as an assignment to a `var`.
    public func copy() -> Payload { self }

    public func toDict() -> [String: Value] { data }

    public mutating func withTrace(_ id: String) { traceId = id }

    /// Used by the Pipeline, when lineage is on.
    public mutating func stamp(_ label: String) { lineage.append(label) }
}
