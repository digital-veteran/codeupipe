// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation
import Yams

/// Reads the layout, in YAML or JSON (JSON is YAML). A key that is two times in one mapping is refused.
/// The types are those of YAML 1.2: "yes" and "2026-01-02" are texts.
///
/// Reads root and layoutPath. Writes layout.
struct ReadLayoutFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        let name = "The layout \(run.layoutPath)"
        guard let text = try? String(contentsOfFile: run.path(run.layoutPath), encoding: .utf8) else {
            throw Refusal("\(name) cannot be read: there is no such file.")
        }
        let layout: Value
        do {
            let node = try Yams.compose(yaml: text, try ReadLayoutFilter.types())
            var left = 100_000
            if let node { try measure(node, 0, &left) }
            layout = value(node?.any)
        } catch let refusal as CannotRead {
            throw Refusal("\(name) cannot be read: \(refusal.message)")
        } catch YamlError.duplicatedKeysInMapping(let keys, let context) {
            // The mark is that of the mapping. The second place of the key is after it.
            let key = keys.first ?? ""
            let lines = text.split(separator: "\n", omittingEmptySubsequences: false)
            let places = lines.indices.filter { $0 + 1 >= context.mark.line && lines[$0].contains(key) }
            let line = places.dropFirst().first.map { $0 + 1 } ?? context.mark.line
            throw Refusal("\(name), line \(line) has the key \(key) two times in one mapping. Keep one.")
        } catch {
            throw Refusal("\(name) cannot be read: \(error)")
        }
        guard let map = layout.map else {
            throw Refusal("\(name) is not a mapping. It starts with keys such as lang: and components:.")
        }
        run.layout = map
    }

    private struct CannotRead: Error { let message: String }

    /// An alias in an alias in an alias can be very many values.
    private func measure(_ node: Node, _ depth: Int, _ left: inout Int) throws {
        left -= 1
        if depth > 50 || left < 0 { throw CannotRead(message: "it is too large.") }
        switch node {
        case .mapping(let map):
            for (key, value) in map {
                // The reader stops the program on such a key.
                guard key.scalar != nil else { throw CannotRead(message: "a key is not a text.") }
                try measure(key, depth + 1, &left)
                try measure(value, depth + 1, &left)
            }
        case .sequence(let list): for one in list { try measure(one, depth + 1, &left) }
        default: break
        }
    }

    private static func types() throws -> Resolver {
        try Resolver.default.removing(.timestamp).removing(.value)
            .replacing(.bool, with: "^(?:true|True|TRUE|false|False|FALSE)$")
            .replacing(.int, with: "^(?:[-+]?(?:0|[1-9][0-9]*))$")
            .replacing(.float, with: "^(?:[-+]?(?:\\.[0-9]+|[0-9]+(?:\\.[0-9]*)?)(?:[eE][-+]?[0-9]+)?)$")
    }

    private func value(_ given: Any?) -> Value {
        switch given {
        case let text as String: .string(text)
        case let flag as Bool: .bool(flag)
        case let number as Int: .number(Double(number))
        case let number as Double: .number(number)
        case let list as [Any]: .list(list.map(value))
        case let map as [AnyHashable: Any]:
            .map(Dictionary(map.map { ("\($0.key)", value($0.value)) }, uniquingKeysWith: { first, _ in first }))
        case nil, is NSNull: .null
        case let other?: .map(["value": .string("\(other)")])  // A date: it is not a text.
        }
    }
}
