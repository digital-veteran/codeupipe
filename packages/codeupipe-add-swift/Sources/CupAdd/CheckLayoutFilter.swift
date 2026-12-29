// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Checks the keys of the layout and the shape of each (conformance/ADD.md, "The keys").
///
/// Reads layout. Writes directory and components.
struct CheckLayoutFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        let layout = run.layout
        try knownKeys(layout, ["lang", "root", "components"], "the layout")
        guard let lang = layout["lang"] else {
            throw Refusal("The layout has no lang:. For this command it is lang: swift.")
        }
        if lang != "swift" {
            throw Refusal("The layout is for \(lang.string ?? "\(lang)"), and this is codeupipe add for swift.")
        }
        if let root = layout["root"] {
            guard let text = root.string, !text.isEmpty else {
                throw Refusal("root: is a directory, such as Sources/Shop/Pricing.")
            }
            run.directory = text
        }
        guard let listed = layout["components"]?.list, !listed.isEmpty else {
            throw Refusal("components: is a list with one component or more, each with kind: and name:.")
        }
        run.components = try listed.map(component)
    }

    private func knownKeys(_ map: [String: Value], _ keys: [String], _ label: String) throws {
        let unknown = map.keys.filter { !keys.contains($0) }.sorted()
        if unknown.isEmpty { return }
        throw Refusal(
            "Unknown key \(unknown.joined(separator: ", ")) in \(label). The keys are: \(keys.joined(separator: ", ")).")
    }

    private func component(_ given: Value) throws -> Component {
        guard let item = given.map else { throw Refusal("A component is a mapping with kind: and name:, not \(given).") }
        let label = item["name"]?.string.map { "component \($0)" } ?? "component with no name"
        try knownKeys(item, ["kind", "name", "description", "steps", "hooks"], "the \(label)")
        guard let kind = item["kind"]?.string else { throw Refusal("The \(label) has no kind:.") }
        guard let name = item["name"]?.string else { throw Refusal("The \(label) has no name:.") }
        var component = Component(kind: kind, name: name)
        if let description = item["description"] {
            guard let text = description.string else { throw Refusal("The description of the \(label) is not a text.") }
            component.description = text
        }
        for key in ["steps", "hooks"] {
            guard let list = item[key] else { continue }
            if kind != "pipeline" { throw Refusal("\(key): is only for a pipeline, and \(name) is a \(kind).") }
            if list.list == nil { throw Refusal("The \(key) of \(name) are a list of names.") }
        }
        component.steps = try (item["steps"]?.list ?? []).map { try step($0, name) }
        component.hooks = try (item["hooks"]?.list ?? []).map {
            guard let hook = $0.string else { throw Refusal("The hooks of \(name) are a list of names.") }
            return hook
        }
        return component
    }

    private func step(_ given: Value, _ of: String) throws -> LayoutStep {
        if let name = given.string { return .name(name) }
        if let map = given.map, map.count == 1, let pair = map["valve"]?.list, pair.count == 2,
            let predicate = pair[0].string, let filter = pair[1].string
        {
            return .valve(predicate, filter)
        }
        throw Refusal("The step \(given) of \(of) cannot be read. A step is a name, or valve: [Predicate, Filter].")
    }
}
