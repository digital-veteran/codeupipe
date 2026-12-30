// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Gives the calls of each pipeline of a layout: a name in steps or hooks is a component of the file, by its name or its type
/// name. A pipeline that has itself as a step is refused.
///
/// Reads components. Writes calls of each component.
struct ResolveStepsFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        let given = run.components
        for i in given.indices { run.components[i].calls = try calls(given[i], given) }
        var done: Set<String> = []
        for component in run.components { try refuseALoop(component, run.components, [], &done) }
    }

    private func find(_ name: String, _ all: [Component], _ of: Component) throws -> Component {
        guard let found = all.first(where: { $0.name == name || $0.typeName == name }) else {
            throw Refusal("\(name), a step of \(of.name), is not a component of the layout.")
        }
        return found
    }

    private func calls(_ component: Component, _ all: [Component]) throws -> [StepCall] {
        let steps = try component.steps.map { step in
            switch step {
            case .name(let name): try self.step(component, try find(name, all, component))
            case .valve(let predicate, let filter): try valve(component, predicate, filter, all)
            }
        }
        let hooks = try component.hooks.map { name in
            let hook = try find(name, all, component)
            if hook.kind != "hook" {
                throw Refusal("\(name) in the hooks of \(component.name) is a \(hook.kind), not a hook.")
            }
            return StepCall(method: "useHook", types: [hook.typeName])
        }
        return steps + hooks
    }

    private func step(_ component: Component, _ used: Component) throws -> StepCall {
        switch used.kind {
        case "predicate":
            throw Refusal(
                "\(used.name) is a predicate. A predicate is not a step: put it in a valve: [\(used.name), Filter].")
        case "hook":
            throw Refusal("\(used.name) is a hook. A hook is not a step: put it in hooks: of \(component.name).")
        default:
            return StepCall(method: "add" + used.kind.prefix(1).uppercased() + used.kind.dropFirst(), types: [used.typeName])
        }
    }

    private func valve(_ component: Component, _ predicate: String, _ filter: String, _ all: [Component]) throws -> StepCall
    {
        let used = try [predicate, filter].map { try find($0, all, component) }
        for (one, wanted) in zip(used, ["predicate", "filter"]) where one.kind != wanted {
            throw Refusal(
                "valve: [\(predicate), \(filter)] in \(component.name): a valve is [Predicate, Filter], and \(one.name) is a "
                    + "\(one.kind), not a \(wanted).")
        }
        return StepCall(method: "addValve", types: used.map(\.typeName))
    }

    private func refuseALoop(_ component: Component, _ all: [Component], _ path: [String], _ done: inout Set<String>)
        throws
    {
        // A pipeline can be a step of many others. One look at it is enough.
        if done.contains(component.typeName) { return }
        let now = path + [component.typeName]
        if let first = path.firstIndex(of: component.typeName) {
            throw Refusal("A pipeline has itself as a step: \(now[first...].joined(separator: " -> ")).")
        }
        for call in component.calls where call.method == "addPipeline" {
            try refuseALoop(try find(call.types[0], all, component), all, now, &done)
        }
        done.insert(component.typeName)
    }
}
