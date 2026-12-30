// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The compiled pipelines of Tests/Expected give what the pipelines give that they come from.
import Codeupipe
import Expected
import Foundation
import Ledger
import Names
import Pricing
import Shop
import Signup
import XCTest

private typealias Input = [String: Codeupipe.Value]

/// Where the Hooks and the observers write what they see.
private final class Lines: @unchecked Sendable {
    private let lock = NSLock()
    private var lines: [String] = []

    func add(_ line: String) { lock.withLock { lines.append(line) } }

    func take() -> [String] {
        lock.withLock {
            defer { lines = [] }
            return lines
        }
    }

    func add(state executed: [String], _ skipped: [String], _ errors: [(String, any Error)], _ timed: some Sequence<String>)
    {
        add("executed \(executed), skipped \(skipped), timed \(timed.sorted())")
        for (label, error) in errors { add("\(label) failed: \(error)") }
    }
}

private struct EventHook: Hook {
    let lines: Lines

    func before(_ step: String, _ payload: Payload) { lines.add("before \(step)") }
    func after(_ step: String, _ payload: Payload) { lines.add("after \(step)") }
    func onError(_ step: String, _ error: any Error, _ payload: Payload) { lines.add("error \(step): \(error)") }
}

private struct PricingEvents: Expected.Pricing.Observer {
    let lines: Lines

    func before(_ step: String, _ data: PricingData) { lines.add("before \(step)") }
    func after(_ step: String, _ data: PricingData) { lines.add("after \(step)") }
    func onError(_ step: String, _ error: any Error, _ data: PricingData) { lines.add("error \(step): \(error)") }
}

private struct EverythingEvents: Everything.Observer {
    let lines: Lines

    func before(_ step: String, _ data: EverythingData) { lines.add("before \(step)") }
    func after(_ step: String, _ data: EverythingData) { lines.add("after \(step)") }
    func onError(_ step: String, _ error: any Error, _ data: EverythingData) { lines.add("error \(step): \(error)") }
}

private struct SignupEvents: Expected.Signup.Observer {
    let lines: Lines

    func before(_ step: String, _ data: SignupData) async { lines.add("before \(step)") }
    func after(_ step: String, _ data: SignupData) { lines.add("after \(step)") }
    func onError(_ step: String, _ error: any Error, _ data: SignupData) { lines.add("error \(step): \(error)") }
}

final class SameOutputTests: XCTestCase {
    private let lines = Lines()

    private func live(_ pipeline: Pipeline, _ input: Input) async -> [String] {
        var state = Codeupipe.State()
        pipeline.useHook(EventHook(lines: lines))
        pipeline.observe(timing: true)
        var out: String
        do {
            out = "\(Value(try await pipeline.runAsync(Payload(input), state: &state).toDict()))"
        } catch { out = "\(error)" }
        lines.add(state: state.executed, state.skipped, state.errors.map { ($0.label, $0.error) }, state.timings.keys)
        lines.add(out)
        return lines.take()
    }

    /// The fields of the data that are present, as JSON, by the name of the key.
    private func text(_ data: Any, _ names: [String: String] = [:], _ other: String? = nil) -> String {
        var fields = other.map { [$0] } ?? []
        for child in Mirror(reflecting: data).children where child.label != "cupOther" {
            guard let value = Mirror(reflecting: child.value).children.first?.value else { continue }
            let shown =
                switch value {
                case let value as Double: Value(value)
                case let value as String: Value(value)
                case let value as Bool: Value(value)
                default: Value.null
                }
            let label = names[child.label!] ?? child.label!
            fields.append("\"\(label)\": " + (shown.isNull ? "\(value)" : "\(shown)"))
        }
        return "{" + fields.sorted().joined(separator: ", ") + "}"
    }

    func testPricing() async throws {
        for (price, qty) in [(100, 12), (50, 2), (9.99, nil)] as [(Double, Double?)] {
            let data = PricingData(price: price, qty: qty)
            var state = Expected.Pricing.State(timing: true)
            let out = try Expected.Pricing.runObserved(data, state: &state, observers: [PricingEvents(lines: lines)])
            lines.add(state: state.executed, state.skipped, state.errors.map { ($0.label, $0.error) }, state.timings.keys)
            lines.add(text(out))
            XCTAssertEqual(try Expected.Pricing.run(data), out)
            let compiled = lines.take()
            var input: Input = ["price": Value(price)]
            if let qty { input["qty"] = Value(qty) }
            let live = await live(PricingPipeline(), input)
            XCTAssertEqual(compiled, live)
        }
    }

    func testNames() async throws {
        let compiled = text(try Expected.Names.run(NamesData()), ["case_": "case"])
        let live = await live(NamesPipeline(), [:]).last
        XCTAssertEqual(compiled, live)
    }

    func testLedger() async {
        for total in [4, 40, 400, nil] as [Double?] {
            let data = LedgerData(total: total, owner: "Ada", cupOther: ["other": [1, nil]])
            var state = Expected.Ledger.State(timing: true)
            var out: String
            do {
                let result = try Expected.Ledger.runObserved(data, state: &state)
                XCTAssertEqual(try Expected.Ledger.run(data), result)
                out = text(result, [:], "\"other\": [1, null]")
            } catch { out = "\(error)" }
            lines.add(state: state.executed, state.skipped, state.errors.map { ($0.label, $0.error) }, state.timings.keys)
            lines.add(out)
            let compiled = lines.take()
            var input: Input = ["owner": "Ada", "other": [1, nil]]
            if let total { input["total"] = Value(total) }
            // The lines that a run with no observer gives too.
            let live = await live(LedgerPipeline(), input).filter { line in
                !["before ", "after ", "error "].contains { line.hasPrefix($0) }
            }
            XCTAssertEqual(compiled, live)
        }
    }

    func testEverything() async {
        let names = ["class_": "class", "other_tags": "other tags"]
        let inputs: [(EverythingData, Input)] = [
            (EverythingData(), [:]),
            (
                EverythingData(email: " Ada@Example.com", note: .null, qty: "3"),
                ["email": " Ada@Example.com", "note": nil, "qty": "3"]
            ),
            (
                EverythingData(email: "A", note: ["a": true, "b": 1], total: 2.5, qty: 3),
                ["email": "A", "note": ["a": true, "b": 1], "qty": 3, "total": 2.5]
            ),
            (EverythingData(email: ""), ["email": ""]),
            (EverythingData(tags: "one"), ["tags": "one"]),
            (EverythingData(tags: .null), ["tags": nil]),
            (EverythingData(tags: ["one", 2], stop: 1), ["tags": ["one", 2], "stop": 1]),
            (EverythingData(qty: 2), ["qty": 2]),
        ]
        for (data, input) in inputs {
            var state = Everything.State(timing: true)
            var out: String
            do {
                let result = try Everything.runObserved(data, state: &state, observers: [EverythingEvents(lines: lines)])
                XCTAssertEqual(try Everything.run(data), result)
                out = text(result, names)
            } catch { out = "\(error)" }
            lines.add(state: state.executed, state.skipped, state.errors.map { ($0.label, $0.error) }, state.timings.keys)
            lines.add(out)
            let compiled = lines.take()
            let live = await live(EverythingPipeline(), input)
            XCTAssertEqual(compiled, live)
        }
    }

    func testSignup() async {
        let inputs: [(SignupData, Input)] = [
            (SignupData(name: "Ada"), ["name": "Ada"]),
            (SignupData(count: 4, name: "Bo", vip: 1), ["name": "Bo", "vip": 1, "count": 4]),
            (SignupData(), [:]),
            (SignupData(name: "C", blocked: true), ["name": "C", "blocked": true]),
            (SignupData(name: "D", cancel: 1), ["name": "D", "cancel": 1]),
        ]
        for (data, input) in inputs {
            var state = Expected.Signup.State(timing: true)
            var out: String
            do {
                let result = try await Expected.Signup.runObserved(
                    data, state: &state, observers: [SignupEvents(lines: lines)])
                out = text(result)
                let plain = try? await Expected.Signup.runAsync(data)
                XCTAssertEqual(plain, result)
            } catch { out = "\(error)" }
            lines.add(state: state.executed, state.skipped, state.errors.map { ($0.label, $0.error) }, state.timings.keys)
            lines.add(out)
            let compiled = lines.take()
            let live = await live(SignupPipeline(), input)
            XCTAssertEqual(compiled, live)
        }
    }
}
