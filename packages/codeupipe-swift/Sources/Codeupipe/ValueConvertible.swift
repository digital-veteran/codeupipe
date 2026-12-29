// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A type of Swift that a Payload can keep: `payload.insert("total", total)`.
public protocol ValueConvertible {
    var value: Value { get }
}

extension Value: ValueConvertible {
    public var value: Value { self }
}

extension Bool: ValueConvertible {
    public var value: Value { .bool(self) }
}

extension Double: ValueConvertible {
    public var value: Value { .number(self) }
}

/// A number of another type is kept as a Double: JSON has one number type.
extension Int: ValueConvertible {
    public var value: Value { .number(Double(self)) }
}

extension String: ValueConvertible {
    public var value: Value { .string(self) }
}

extension Array: ValueConvertible where Element: ValueConvertible {
    public var value: Value { .list(map(\.value)) }
}

extension Dictionary: ValueConvertible where Key == String, Value: ValueConvertible {
    public var value: Codeupipe.Value { .map(mapValues(\.value)) }
}

/// nil is kept as null.
extension Optional: ValueConvertible where Wrapped: ValueConvertible {
    public var value: Value { self?.value ?? .null }
}
