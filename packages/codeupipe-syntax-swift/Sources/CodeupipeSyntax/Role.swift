// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
/// What a type is to codeupipe, from its supertypes.
public struct Role: Sendable, Equatable {
    /// "Filter", "Tap", "Predicate", "Hook" or "Pipeline".
    public let name: String
    /// AsyncFilter, AsyncTap or AsyncHook.
    public let waits: Bool
    /// FilterOf<Order>: data of its own.
    public let ofOwnData: Bool

    public init(name: String, waits: Bool, ofOwnData: Bool) {
        self.name = name
        self.waits = waits
        self.ofOwnData = ofOwnData
    }

    static let names: Set<String> = ["Filter", "Tap", "Predicate", "Hook", "Pipeline"]
}

extension Source {
    /// The role of a type. It is nil for a plain type, and for a Filter with the name of another module before it.
    public func role(of type: TypeDeclaration) -> Role? {
        if type.keyword == "protocol" { return nil }
        for supertype in type.supertypes {
            // "@unchecked Codeupipe.Filter" is one too.
            let words = supertype.all.filter { at($0).isWord && !at($0 - 1).at("@") }
            if let first = words.first, at(first + 1).at("."), !at(first).at("Codeupipe") { continue }
            let waits = supertype.name.hasPrefix("Async")
            let ofOwnData = supertype.name.hasSuffix("Of")
            let name = String(supertype.name.dropFirst(waits ? 5 : 0).dropLast(ofOwnData ? 2 : 0))
            if Role.names.contains(name) { return Role(name: name, waits: waits, ofOwnData: ofOwnData) }
        }
        return nil
    }
}
