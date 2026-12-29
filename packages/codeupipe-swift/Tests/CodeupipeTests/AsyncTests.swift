// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import PricingAsync
import XCTest

final class AsyncTests: XCTestCase {
    func testRunAsyncRunsBothKindsOfStepInOrder() async throws {
        let log = Log()
        let pipeline = Pipeline()
        pipeline.useHook(LogHook(log: log))
        pipeline.useHook(SlowHook(log: log))
        pipeline.addFilter(AddFilter())
        pipeline.addValve(HasPredicate(key: "n"), SlowFilter())
        pipeline.addValve(HasPredicate(key: "missing"), SlowFilter())
        pipeline.addTap(FailTap())
        pipeline.addPipeline(AddTwicePipeline())
        var state = State()
        let result = try await pipeline.runAsync([:], state: &state)
        XCTAssertEqual(result.toDict(), ["n": 3, "slow": true])
        XCTAssertEqual(state.executed, ["AddFilter", "SlowFilter", "FailTap", "AddTwicePipeline"])
        XCTAssertEqual(state.skipped, ["SlowFilter#2"])
        XCTAssertEqual(state.errors.map(\.label), ["FailTap"])
        XCTAssertEqual(log.lines.prefix(4), ["before:", "slow before:", "before:AddFilter", "slow before:AddFilter"])
    }

    func testRunRefusesAnAsyncStepOrHookBeforeAStepRuns() {
        let log = Log()
        let inner = Pipeline()
        inner.addFilter(SlowFilter())
        let nested = Pipeline()
        nested.useHook(LogHook(log: log))
        nested.addFilter(AddFilter())
        nested.addPipeline(inner)
        let hooked = Pipeline()
        hooked.useHook(SlowHook(log: log))
        for (pipeline, label) in [(nested, "SlowFilter"), (hooked, "SlowHook")] {
            XCTAssertThrowsError(try pipeline.run([:])) {
                XCTAssertEqual("\($0)", "run cannot run async step \(label). Use runAsync")
            }
        }
        XCTAssertEqual(log.lines, [])
    }

    func testACancelledRunEndsAndIsNotAFailureOfAStep() async {
        for cancel in [true, false] {
            let log = Log()
            let pipeline = Pipeline()
            pipeline.useHook(LogHook(log: log))
            if cancel { pipeline.addFilter(CancelFilter()) } else { pipeline.addTap(CancelTap()) }
            do {
                _ = try await pipeline.runAsync([:])
                XCTFail("the run goes on")
            } catch {
                XCTAssertTrue(error is CancellationError)
            }
            XCTAssertTrue(log.lines.allSatisfy { !$0.hasPrefix("error") })
            XCTAssertEqual(pipeline.state.errors.count, 0)
        }
    }

    func testTheAsyncExampleAsksForTheRate() async throws {
        let result = try await PricingAsyncPipeline().runAsync(["price": 100, "tier": "gold"])
        XCTAssertEqual(result.toDict(), ["price": 80, "rate": 0.2, "tier": "gold"])
    }
}
