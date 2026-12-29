// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.

/// A parameter of a function: `for tier: String = "a"`.
public struct Parameter: Sendable {
    /// The name in a call: "for". It is "_" for none.
    public let label: String
    public let name: String
    public let nameAt: Int
    public let type: Range<Int>
    /// The default value, without its "=".
    public let value: Range<Int>
}

/// A function or an init. The name of an init is "init".
public struct Function: Sendable {
    public let name: String
    public let nameAt: Int
    /// From the first modifier to the end of the body.
    public let all: Range<Int>
    public let modifiers: [String]
    public let isGeneric: Bool
    public let parameters: [Parameter]
    /// "async", "throws", "rethrows".
    public let effects: [String]
    public let result: Range<Int>
    /// Inside of the braces, or nil for one with no body.
    public let body: Range<Int>?
}

public struct Variable: Sendable {
    public let name: String
    public let nameAt: Int
    public let all: Range<Int>
    /// With "let" or "var".
    public let modifiers: [String]
    public let type: Range<Int>
    /// After "=". It is empty when there is none.
    public let value: Range<Int>
    /// Inside of the braces of a computed variable, or of its observers.
    public let accessors: Range<Int>

    /// It has a place of its own in a value of the type: it is not static and not computed.
    public var isStored: Bool { !modifiers.contains("static") && !modifiers.contains("class") && accessors.isEmpty }

    public var isConstant: Bool { modifiers.contains("let") }
}

/// An entry of the list after ":": "Filter", "@unchecked Sendable", "FilterOf<Order>".
public struct Supertype: Sendable {
    /// The name with no arguments and with no module.
    public let name: String
    public let all: Range<Int>
}

/// A struct, a class, an enum, a protocol, an actor or an extension.
public struct TypeDeclaration: Sendable {
    public let name: String
    public let nameAt: Int
    /// "struct", "class", "enum", "protocol", "actor" or "extension".
    public let keyword: String
    public let all: Range<Int>
    public let modifiers: [String]
    public let isGeneric: Bool
    public let supertypes: [Supertype]
    /// From ":" to the body.
    public let supertypeClause: Range<Int>
    /// Inside of the braces.
    public let body: Range<Int>
    public let members: Members

    public var functions: [Function] { members.functions }
    public var variables: [Variable] { members.variables }
    public var types: [TypeDeclaration] { members.types }
    public var initializers: [Function] { members.initializers }
}

/// A typealias, which is its name and all of it.
public struct Alias: Sendable {
    public let name: String
    public let all: Range<Int>
}

/// What a type, or the top level of a file, declares.
public struct Members: Sendable {
    public internal(set) var types: [TypeDeclaration] = []
    public internal(set) var extensions: [TypeDeclaration] = []
    public internal(set) var functions: [Function] = []
    public internal(set) var variables: [Variable] = []
    public internal(set) var initializers: [Function] = []
    public internal(set) var aliases: [Alias] = []
    /// The code that is not in a declaration: that of a `main.swift`, or a case of an enum.
    public internal(set) var other: [Range<Int>] = []
}

/// What the top level of a file declares.
public struct Declarations: Sendable {
    /// Each import, as it is: "import Foundation", "@testable import struct Shop.Order".
    public internal(set) var imports: [String] = []
    public internal(set) var members = Members()

    public var types: [TypeDeclaration] { members.types }
    public var extensions: [TypeDeclaration] { members.extensions }
    public var functions: [Function] { members.functions }
    public var variables: [Variable] { members.variables }
}
