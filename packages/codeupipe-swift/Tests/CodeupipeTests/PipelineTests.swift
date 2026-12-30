// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Pricing
import XCTest

final class PipelineTests: XCTestCase {
    func testStepsRunInOrderOnACopyAndStateHasWhatRan() throws {
        let pipeline = Pipeline()
        pipeline.addFilter(AddFilter())
        pipeline.addValve(HasPredicate(key: "missing"), AddFilter(by: 10))
        pipeline.addValve(HasPredicate(key: "n"), AddFilter(by: 5))
        pipeline.addTap(FailTap())
        pipeline.addPipeline(AddTwicePipeline())
        pipeline.addPipeline(Pipeline())
        let input: Payload = ["n": 1]
        var state = State()
        XCTAssertEqual(try pipeline.run(input, state: &state).toDict(), ["n": 9])
        XCTAssertEqual(input.toDict(), ["n": 1])
        XCTAssertEqual(
            pipeline.labels, ["AddFilter", "AddFilter#2", "AddFilter#3", "FailTap", "AddTwicePipeline", "Pipeline"])
        XCTAssertEqual(state.executed, ["AddFilter", "AddFilter#3", "FailTap", "AddTwicePipeline", "Pipeline"])
        XCTAssertEqual(state.skipped, ["AddFilter#2"])
        XCTAssertEqual(state.errors.map(\.label), ["FailTap"])
        XCTAssertEqual(state.errors.first?.error as? Broken, Broken("tap"))
        XCTAssertEqual(pipeline.state.executed, state.executed)
    }

    func testHooksSeeAFailureOfAStepAndThenOfThePipeline() {
        let log = Log()
        let pipeline = Pipeline()
        pipeline.useHook(LogHook(log: log))
        pipeline.addFilter(AddFilter())
        pipeline.addValve(FailPredicate(), AddFilter())
        pipeline.addFilter(AddFilter())
        XCTAssertThrowsError(try pipeline.run([:])) { XCTAssertEqual($0 as? Broken, Broken("no answer")) }
        XCTAssertEqual(
            log.lines,
            [
                "before:", "before:AddFilter", "after:AddFilter", "before:AddFilter#2", "error:AddFilter#2:no answer",
                "error::no answer",
            ])
        XCTAssertEqual(pipeline.state.executed, ["AddFilter"])
    }

    func testAFailureOfAHookFailsTheStep() async {
        for (event, lines, executed) in [
            ("before", ["before:"], []), ("after", ["before:", "before:AddFilter"], ["AddFilter"]),
        ] {
            for waits in [false, true] {
                let log = Log()
                let pipeline = Pipeline()
                pipeline.observe()
                pipeline.useHook(FailHook(event: event))
                pipeline.useHook(LogHook(log: log))
                pipeline.addFilter(AddFilter())
                do {
                    _ = waits ? try await pipeline.runAsync([:]) : try pipeline.run([:])
                    XCTFail("the run goes on")
                } catch {
                    XCTAssertEqual(error as? Broken, Broken("hook"))
                }
                XCTAssertEqual(log.lines, lines + ["error:AddFilter:hook", "error::hook"])
                XCTAssertEqual(pipeline.state.executed, executed)
                XCTAssertEqual(Array(pipeline.state.timings.keys), ["AddFilter"])
            }
        }
    }

    func testANestedPipelineThatFailsLeavesTheDataAsItWas() {
        final class SeenHook: Hook, @unchecked Sendable {
            var seen: Payload?
            func onError(_ step: String, _ error: any Error, _ payload: Payload) { seen = payload }
        }
        let inner = Pipeline()
        inner.addFilter(FailFilter())
        let pipeline = Pipeline()
        let hook = SeenHook()
        pipeline.useHook(hook)
        pipeline.addPipeline(inner)
        XCTAssertThrowsError(try pipeline.run(["n": 1]))
        XCTAssertEqual(hook.seen, ["n": 1])
    }

    func testTimingAndLineageAreOffUntilObserveTurnsThemOn() throws {
        let pipeline = AddTwicePipeline()
        XCTAssertEqual(try pipeline.run([:]).lineage, [])
        XCTAssertTrue(pipeline.state.timings.isEmpty)
        pipeline.observe(timing: true, lineage: true)
        XCTAssertEqual(try pipeline.run([:]).lineage, ["AddFilter", "AddFilter#2"])
        XCTAssertEqual(Set(pipeline.state.timings.keys), ["AddFilter", "AddFilter#2"])
    }

    func testOnePipelineRunsInManyThreads() async throws {
        let pipeline = AddTwicePipeline()
        let sum = try await withThrowingTaskGroup(of: Double.self) { group in
            for n in 0..<200 {
                group.addTask { try pipeline.run(["n": .number(Double(n))]).get("n")?.number ?? 0 }
            }
            return try await group.reduce(0, +)
        }
        XCTAssertEqual(sum, 199 * 100 + 400)
        XCTAssertEqual(pipeline.state.executed, ["AddFilter", "AddFilter#2"])
    }

    func testATypeOfYourOwn() throws {
        struct Order: Sendable, Equatable {
            var qty = 0.0
            var bulk = false
        }
        struct BulkPredicate: PredicateOf {
            func test(_ order: Order) -> Bool { order.qty >= 10 }
        }
        struct MarkBulkFilter: FilterOf {
            func call(_ order: inout Order) { order.bulk = true }
        }
        let pipeline = PipelineOf<Order>()
        pipeline.addValve(BulkPredicate(), MarkBulkFilter())
        pipeline.observe(lineage: true)
        XCTAssertEqual(try pipeline.run(Order(qty: 12)), Order(qty: 12, bulk: true))
        XCTAssertEqual(try pipeline.run(Order(qty: 2)), Order(qty: 2))
    }

    func testTheExamplePricesAnOrder() throws {
        let pipeline = PricingPipeline()
        XCTAssertEqual(try pipeline.run(["price": 100, "qty": 12]).toDict(), ["price": 90, "qty": 12, "bulk": true])
        XCTAssertEqual(try pipeline.run(["price": 100, "qty": 2]).toDict(), ["price": 90, "qty": 2])
        XCTAssertEqual(pipeline.state.skipped, ["MarkBulkFilter"])
    }
}
