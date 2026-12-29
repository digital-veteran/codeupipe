// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// The type of a key of the data: that of each value that the steps write or read, when it is one type.
enum KeyKind: String, Sendable, CaseIterable {
    case number = "Double"
    case bool = "Bool"
    case string = "String"
    case any = "Value"

    /// The case of a Value that has it: ".number".
    // cup: allow-plain part of TypeKeysFilter: the keys of the data
    var accessor: String {
        switch self {
        case .number: "number"
        case .bool: "bool"
        case .string: "string"
        case .any: "any"
        }
    }
}

struct Key: Sendable {
    let name: String
    let field: String
    fileprivate(set) var seen: Set<KeyKind> = []

    /// A key that is only tested or removed is any, too.
    var kind: KeyKind { seen.count == 1 ? seen.first! : .any }
    var isTyped: Bool { kind != .any }
}

/// The keys of the data, in the order in which the steps name them.
struct Keys: Sendable {
    private(set) var all: [Key] = []

    mutating func at(_ name: String) -> Key { all[index(name)] }

    mutating func see(_ name: String, _ kind: KeyKind) { all[index(name)].seen.insert(kind) }

    // cup: allow-plain part of TypeKeysFilter: the keys of the data
    private mutating func index(_ name: String) -> Int {
        if let found = all.firstIndex(where: { $0.name == name }) { return found }
        all.append(Key(name: name, field: field(name)))
        return all.count - 1
    }

    /// A key can be any text, and a field is a name of Swift.
    // cup: allow-plain part of TypeKeysFilter: the keys of the data
    private func field(_ name: String) -> String {
        var out = String(
            name.unicodeScalars.map {
                $0.isASCII && $0.properties.isAlphabetic || ("0"..."9").contains($0) ? Character($0) : "_"
            })
        if out.isEmpty || out.first!.isNumber || out.first == "_" || out.hasPrefix("cup") { out = "key_" + out }
        if Keys.words.contains(out) { out += "_" }
        let used = Set(all.map(\.field))
        return used.contains(out) ? (2...).lazy.map { "\(out)_\($0)" }.first { !used.contains($0) }! : out
    }

    private static let words: Set<String> = [
        "Any", "Protocol", "Self", "Type", "as", "associatedtype", "await", "break", "case", "catch", "class", "continue",
        "default", "defer",
        "deinit", "do", "else", "enum", "extension", "fallthrough", "false", "fileprivate", "for", "func", "guard", "if",
        "import", "in",
        "init", "inout", "internal", "is", "let", "nil", "operator", "precedencegroup", "private", "protocol", "public",
        "repeat", "rethrows",
        "return", "self", "static", "struct", "subscript", "super", "switch", "throw", "throws", "true", "try", "typealias",
        "var", "where",
        "while",
    ]
}
