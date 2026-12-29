// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// The parts of a module that are the same for each pipeline. They are the types of codeupipe, in plain code.
enum Support {
    /// Value, for the keys that have more than one type.
    static let value = """
        /// A value of a key that has more than one type. A number is a Double, and a literal is a Value.
        public enum Value: Equatable, Sendable {
            case null
            case bool(Bool)
            case number(Double)
            case string(String)
            case list([Value])
            case map([String: Value])

            fileprivate init(_ value: some CupConvertible) { self = value.cupValue }

            public var isNull: Bool { self == .null }
            public var bool: Bool? { if case .bool(let value) = self { value } else { nil } }
            public var number: Double? { if case .number(let value) = self { value } else { nil } }
            public var string: String? { if case .string(let value) = self { value } else { nil } }
            public var list: [Value]? { if case .list(let value) = self { value } else { nil } }
            public var map: [String: Value]? { if case .map(let value) = self { value } else { nil } }
        }

        fileprivate protocol CupConvertible {
            var cupValue: Value { get }
        }
        """

    static let make = """
        private static func cupValue(_ value: Value) -> Value { value }

        private static func cupValue(_ value: some CupConvertible) -> Value { value.cupValue }
        """

    static let get = """
        private static func cupGet(_ value: Value?, _ fallback: Value) -> Value {
            if let value { value } else { fallback }
        }
        """

    static func valueExtensions(_ module: String) -> String {
        """
        extension \(module).Value: ExpressibleByNilLiteral, ExpressibleByBooleanLiteral, ExpressibleByIntegerLiteral,
            ExpressibleByFloatLiteral, ExpressibleByStringInterpolation, ExpressibleByArrayLiteral, ExpressibleByDictionaryLiteral
        {
            public init(nilLiteral: ()) { self = .null }
            public init(booleanLiteral value: Bool) { self = .bool(value) }
            public init(integerLiteral value: Int) { self = .number(Double(value)) }
            public init(floatLiteral value: Double) { self = .number(value) }
            public init(stringLiteral value: String) { self = .string(value) }
            public init(arrayLiteral elements: Self...) { self = .list(elements) }
            public init(dictionaryLiteral elements: (String, Self)...) {
                self = .map(Dictionary(elements, uniquingKeysWith: { _, last in last }))
            }
        }

        extension \(module).Value: CustomStringConvertible {
            /// The value as JSON, with the keys of a map in the order of their names.
            public var description: String {
                switch self {
                case .null: "null"
                case .bool(let value): String(value)
                case .number(let value): abs(value) < 1e15 && value == Double(Int64(value)) ? String(Int64(value)) : String(value)
                case .string(let value): Self.quoted(value)
                case .list(let items): "[" + items.map(\\.description).joined(separator: ", ") + "]"
                case .map(let items):
                    "{" + items.sorted { $0.key < $1.key }.map { Self.quoted($0.key) + ": " + $0.value.description }.joined(separator: ", ") + "}"
                }
            }

            private static func quoted(_ text: String) -> String {
                var out = "\\""
                for scalar in text.unicodeScalars {
                    switch scalar {
                    case "\\"": out += "\\\\\\""
                    case "\\\\": out += "\\\\\\\\"
                    case "\\n": out += "\\\\n"
                    case "\\t": out += "\\\\t"
                    case "\\r": out += "\\\\r"
                    case _ where scalar.value < 32:
                        let hex = String(scalar.value, radix: 16)
                        out += "\\\\u" + String(repeating: "0", count: 4 - hex.count) + hex
                    default: out.unicodeScalars.append(scalar)
                    }
                }
                return out + "\\""
            }
        }

        extension \(module).Value: \(module).CupConvertible {
            fileprivate var cupValue: \(module).Value { self }
        }

        extension Bool: \(module).CupConvertible {
            fileprivate var cupValue: \(module).Value { .bool(self) }
        }

        extension Double: \(module).CupConvertible {
            fileprivate var cupValue: \(module).Value { .number(self) }
        }

        extension Int: \(module).CupConvertible {
            fileprivate var cupValue: \(module).Value { .number(Double(self)) }
        }

        extension String: \(module).CupConvertible {
            fileprivate var cupValue: \(module).Value { .string(self) }
        }

        extension Array: \(module).CupConvertible where Element: \(module).CupConvertible {
            fileprivate var cupValue: \(module).Value { .list(map(\\.cupValue)) }
        }

        extension Dictionary: \(module).CupConvertible where Key == String, Value: \(module).CupConvertible {
            fileprivate var cupValue: \(module).Value { .map(mapValues(\\.cupValue)) }
        }

        extension Optional: \(module).CupConvertible where Wrapped: \(module).CupConvertible {
            fileprivate var cupValue: \(module).Value { self?.cupValue ?? .null }
        }
        """
    }

    static let state = """
        /// An error of a run: the label of the step that failed, and the error.
        public struct StepFailure: Sendable {
            public let label: String
            public let error: any Error
        }

        /// What happened in one run.
        public struct State: Sendable {
            public fileprivate(set) var executed: [String] = []
            public fileprivate(set) var skipped: [String] = []
            public fileprivate(set) var errors: [StepFailure] = []
            /// The time of each step, by label, when the run is timed.
            public fileprivate(set) var timings: [String: Duration] = [:]
            fileprivate let timing: Bool

            public init(timing: Bool = false) { self.timing = timing }
        }
        """

    /// Observer, and the part of a run that tells it.
    static func watch(_ data: String, _ waits: Bool) -> String {
        let marks = waits ? "async throws" : "throws"
        let mark = waits ? "try await" : "try"
        let cancel = waits ? "\n        if error is CancellationError { return }" : ""
        return """
            /// Sees each step of a run. The label of the pipeline itself is "".
            public protocol Observer: Sendable {
                func before(_ step: String, _ data: \(data)) \(marks)
                func after(_ step: String, _ data: \(data)) \(marks)
                func onError(_ step: String, _ error: any Error, _ data: \(data)) \(marks)
            }

            private struct CupWatch {
                var state: State
                let observers: [any Observer]
                private var started: ContinuousClock.Instant?

                init(_ state: State, _ observers: [any Observer]) {
                    self.state = State(timing: state.timing)
                    self.observers = observers
                }

                mutating func before(_ step: String, _ data: \(data)) \(marks) {
                    if state.timing { started = .now }
                    for observer in observers { \(mark) observer.before(step, data) }
                }

                mutating func after(_ step: String, _ ran: Bool, _ data: \(data)) \(marks) {
                    if ran { state.executed.append(step) } else { state.skipped.append(step) }
                    for observer in observers { \(mark) observer.after(step, data) }
                    if let started { state.timings[step] = .now - started }
                }

                mutating func failed(_ step: String, _ error: any Error, _ data: \(data)) \(marks) {
                    if let started { state.timings[step] = .now - started }\(cancel.replacing("\n", with: "\n        "))
                    for observer in observers { \(mark) observer.onError(step, error, data) }
                    for observer in observers { \(mark) observer.onError("", error, data) }
                }

                func end(_ data: \(data)) \(marks) {
                    for observer in observers { \(mark) observer.after("", data) }
                }
            }
            """
    }

    static func observerExtension(_ module: String, _ data: String) -> String {
        """
        extension \(module).Observer {
            public func before(_ step: String, _ data: \(data)) {}
            public func after(_ step: String, _ data: \(data)) {}
            public func onError(_ step: String, _ error: any Error, _ data: \(data)) {}
        }
        """
    }
}
