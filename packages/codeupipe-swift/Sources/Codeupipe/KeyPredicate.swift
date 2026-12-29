// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// The type that a ``KeyPredicate`` asks for.
public enum KeyType: Sendable, CaseIterable {
    /// Each value, also null: the key is there.
    case any
    case null, bool, number, string, list, map
}

/// KeyPredicate is true when the Payload has the key and its value has the type. With no type the key is only there, also
/// with a null value.
///
///     KeyPredicate("price", .number)
///
/// It is the one Predicate that the library has. A tool can read which key it is about, which it cannot do for a
/// Predicate of your own.
public struct KeyPredicate: Predicate {
    public let key: String
    public let type: KeyType

    public init(_ key: String, _ type: KeyType = .any) {
        self.key = key
        self.type = type
    }

    public func test(_ payload: Payload) -> Bool {
        guard let value = payload.get(key) else { return false }
        return switch (type, value) {
        case (.any, _), (.null, .null), (.bool, .bool), (.number, .number), (.string, .string), (.list, .list), (.map, .map):
            true
        default: false
        }
    }
}
