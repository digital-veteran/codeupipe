// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The Swift conformance runner: it runs the cases and reports what happened.
//
//     cup-runner <target> < cases.json > results.json
//
//     run         the Pipeline of packages/codeupipe-swift
//     run_async   its runAsync, with async and sync steps in turn
//     bench:run   the same as run, timed on the scenarios of conformance/bench
//
// The runner never judges: conformance/run.py compares the results of every target with the same expectations.
import Codeupipe
import CodeupipeSyntax
import Foundation

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
func filterOf(_ spec: Spec, _ sink: Sink) throws -> any Filter {
    let op = try spec.text("op")
    return switch op {
    // A Payload is changed in place, so "mutate" is the same as "set".
    case "set", "mutate": SetFilter(key: try spec.text("key"), value: try spec.value("value"))
    case "append": AppendFilter(key: try spec.text("key"), value: try spec.value("value"))
    case "copy": CopyFilter(from: try spec.text("from"), to: try spec.text("to"))
    case "add": AddFilter(key: try spec.text("key"), by: try spec.value("by").number ?? 0)
    case "remove": RemoveFilter(key: try spec.text("key"))
    case "merge": MergeFilter(other: try spec.payload("value"))
    case "has": HasFilter(key: try spec.text("key"), to: try spec.text("to"))
    case "fail": FailFilter(message: try spec.text("message"))
    case "run_again": RunAgainFilter(sink: sink, input: try spec.payload("input"))
    case "to_dict": ToDictFilter(to: try spec.text("to"))
    case "fork": ForkFilter(key: try spec.text("key"), value: try spec.value("value"), to: try spec.text("to"))
    default: throw Unsupported(reason: "unknown filter op '\(op)'")
    }
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
func tapOf(_ spec: Spec, _ sink: Sink) throws -> any Tap {
    let op = try spec.text("op")
    return switch op {
    case "record": RecordTap(sink: sink, key: try spec.text("key"))
    case "fail": FailTap(message: try spec.text("message"))
    case "noop": NoopTap()
    default: throw Unsupported(reason: "unknown tap op '\(op)'")
    }
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
func predicateOf(_ spec: Spec) throws -> any Codeupipe.Predicate {
    let op = try spec.text("op")
    return switch op {
    case "equals": EqualsPredicate(key: try spec.text("key"), value: try spec.value("value"))
    case "truthy": TruthyPredicate(key: try spec.text("key"))
    case "key": KeyPredicate(try spec.text("key"), try typeOf(spec.fields["type"]))
    default: throw Unsupported(reason: "unknown valve op '\(op)'")
    }
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
func typeOf(_ name: Value?) throws -> KeyType {
    guard let name, !name.isNull else { return .any }
    guard let type = KeyType.allCases.first(where: { .string("\($0)") == name }) else {
        throw Unsupported(reason: "unknown type \(name)")
    }
    return type
}

// cup: allow-plain the entry of the runner: it builds the pipeline of a case from its JSON
func build(_ steps: [Spec], _ target: Target, _ sink: Sink) throws {
    for spec in steps {
        let kind = try spec.text("kind")
        switch kind {
        case "filter": target.add(filter: try filterOf(spec, sink), waits: spec.isTrue("async"))
        case "tap": target.add(tap: try tapOf(spec, sink))
        case "valve":
            target.add(
                predicate: try predicateOf(try spec.spec("when")), filter: try filterOf(try spec.spec("filter"), sink))
        case "pipeline":
            let inner = Target(mixed: target.mixed)
            try build(try spec.specs("steps"), inner, sink)
            target.pipeline.addPipeline(inner.pipeline)
        default: throw Unsupported(reason: "unknown step kind '\(kind)'")
        }
    }
}

// cup: allow-plain the entry of the runner: it plays one case and reports what the run did
func runCase(_ spec: Spec, mixed: Bool) async throws -> [String: Value] {
    let sink = Sink()
    let steps = try spec.specs("steps")
    let target = Target(mixed: mixed)
    try build(steps, target, sink)
    // The cases name their steps, and the runtime reports labels (conformance/API.md). A label that is not of a step
    // stays as it is, and fails the comparison.
    let names = Dictionary(uniqueKeysWithValues: zip(target.pipeline.labels, try steps.map { try $0.text("name") }))
    let named = { (labels: [String]) in Value(labels.map { names[$0] ?? $0 }) }
    let report = { (state: State) -> Value in
        ["executed": named(state.executed), "skipped": named(state.skipped), "errors": named(state.errors.map(\.label))]
    }

    let waits = spec.fields["hooks"] == "async"
    let hooks = waits || spec.isTrue("hooks")
    if waits {
        target.pipeline.useHook(AwaitedHook(sink: sink))
    } else if hooks {
        target.pipeline.useHook(RecordHook(sink: sink))
    }

    // A run_again step runs this pipeline again, as the other runners do.
    sink.runAgain = { input in
        var state = State()
        _ = try await target.pipeline.runAsync(input, state: &state)
        sink.innerStates.append(state)
    }
    sink.runAgainNow = { input in
        var state = State()
        _ = try target.pipeline.run(input, state: &state)
        sink.innerStates.append(state)
    }

    let input = try spec.payload("input")
    var given = State()
    let givesState = spec.isTrue("given_state")
    var result: [String: Value] = [:]
    do {
        let output = givesState ? try await target.run(input, state: &given) : try await target.run(input)
        result["output"] = .map(output.toDict())
    } catch {
        result["error"] = .string("\(error)")
    }
    result["id"] = spec.fields["id"]
    result["pipeline_state"] = report(target.pipeline.state)
    result["state"] = report(givesState ? given : target.pipeline.state)
    result["inner_states"] = .list(sink.innerStates.map(report))
    result["taps"] = .list(sink.taps)
    if hooks { result["hooks"] = Value(sink.events.map { "\($0.kind):\(names[$0.step] ?? $0.step)" }) }
    result["input_after"] = .map(input.toDict())
    return result
}

// cup: allow-plain the runner of the benchmark
func benchCase(_ spec: Spec) throws -> [String: Value] {
    let target = Target(mixed: false)
    try build(try spec.specs("steps"), target, Sink())
    if spec.fields["hooks"] != nil { target.pipeline.useHook(NoopHook()) }
    var result = try Bench.measure(target.pipeline, try spec.payload("input"))
    result["id"] = spec.fields["id"]
    return result
}

let name = CommandLine.arguments.dropFirst().first ?? ""
guard ["run", "run_async", "bench:run"].contains(name) else {
    FileHandle.standardError.write(Data("unknown target '\(name)'. The targets are: run, run_async, bench:run\n".utf8))
    exit(2)
}
let cases = try JsonReader.read(String(decoding: FileHandle.standardInput.readDataToEndOfFile(), as: UTF8.self)).list ?? []
var results: [Value] = []
for one in cases {
    let spec = Spec(fields: one.map ?? [:])
    do {
        results.append(.map(name == "bench:run" ? try benchCase(spec) : try await runCase(spec, mixed: name == "run_async")))
    } catch let unsupported as Unsupported {
        results.append(["id": spec.fields["id"] ?? .null, "unsupported": .string(unsupported.reason)])
    }
}
print(Value.list(results))
