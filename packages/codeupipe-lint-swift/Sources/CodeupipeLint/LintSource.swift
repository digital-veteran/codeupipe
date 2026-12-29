// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import CodeupipeSyntax
import Foundation

/// A type at the top level of a file that is a primitive. The role is "Filter", "Tap" and so on.
struct Primitive: Sendable {
    let role: String
    let type: TypeDeclaration
}

/// A file that was read: its tokens, what it declares, and its markers.
struct LintSource: Sendable {
    let code: Source
    let file: Declarations
    let markers: [Marker]
    let primitives: [Primitive]
    /// The role of each primitive, by its name. A role can be given in an extension: `extension Discount: Filter {}`.
    private let roles: [String: String]

    init(code: Source, file: Declarations, markers: [Marker]) {
        self.code = code
        self.file = file
        self.markers = markers
        let given = (file.types + file.extensions).compactMap { type in code.role(of: type).map { (type.name, $0.name) } }
        let roles = Dictionary(given, uniquingKeysWith: { first, _ in first })
        self.roles = roles
        primitives = file.types.compactMap { type in roles[type.name].map { Primitive(role: $0, type: type) } }
    }

    /// The types and the extensions, each with its role, or nil for one that is not a primitive.
    var parts: [(type: TypeDeclaration, role: String?)] { (file.types + file.extensions).map { ($0, roles[$0.name]) } }

    /// A file of tests: in the directory Tests, or its name ends with Test or Tests.
    var isTest: Bool {
        let name = (code.path as NSString).lastPathComponent.dropLast(".swift".count)
        return name.hasSuffix("Test") || name.hasSuffix("Tests") || "/\(code.path)".contains("/Tests/")
    }

    /// The methods of the primitives with one of the roles.
    // cup: allow-plain a query that two rules use
    func stepMethods(_ wanted: Set<String>) -> [(step: Primitive, method: Function, body: Range<Int>)] {
        parts.flatMap { type, role -> [(Primitive, Function, Range<Int>)] in
            guard let role, wanted.contains(role) else { return [] }
            return type.functions.compactMap { method in method.body.map { (Primitive(role: role, type: type), method, $0) }
            }
        }
    }
}
