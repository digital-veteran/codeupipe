// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// The steps of the tests.
struct Broken: Error, Equatable, CustomStringConvertible {
    let description: String
    init(_ description: String) { self.description = description }
}

struct AddFilter: Filter {
    var key = "n"
    var by = 1.0

    func call(_ payload: inout Payload) {
        payload.insert(key, (payload.get(key)?.number ?? 0) + by)
    }
}

struct FailFilter: Filter {
    func call(_ payload: inout Payload) throws {
        payload.insert("touched", true)
        throw Broken("no")
    }
}

struct SlowFilter: AsyncFilter {
    func call(_ payload: inout Payload) async throws {
        await Task.yield()
        payload.insert("slow", true)
    }
}

struct CancelFilter: AsyncFilter {
    func call(_ payload: inout Payload) async throws { throw CancellationError() }
}

struct HasPredicate: Predicate {
    let key: String
    func test(_ payload: Payload) -> Bool { payload.has(key) }
}

struct FailPredicate: Predicate {
    func test(_ payload: Payload) throws -> Bool { throw Broken("no answer") }
}

struct FailTap: Tap {
    func observe(_ payload: Payload) throws { throw Broken("tap") }
}

struct CancelTap: AsyncTap {
    func observe(_ payload: Payload) async throws { throw CancellationError() }
}

final class Log: @unchecked Sendable {
    var lines: [String] = []
}

struct LogHook: Hook {
    let log: Log
    func before(_ step: String, _ payload: Payload) { log.lines.append("before:\(step)") }
    func after(_ step: String, _ payload: Payload) { log.lines.append("after:\(step)") }
    func onError(_ step: String, _ error: any Error, _ payload: Payload) { log.lines.append("error:\(step):\(error)") }
}

struct SlowHook: AsyncHook {
    let log: Log
    func before(_ step: String, _ payload: Payload) async {
        await Task.yield()
        log.lines.append("slow before:\(step)")
    }
}

struct FailHook: Hook {
    let event: String
    func before(_ step: String, _ payload: Payload) throws { try fail("before", step) }
    func after(_ step: String, _ payload: Payload) throws { try fail("after", step) }

    private func fail(_ now: String, _ step: String) throws {
        if now == event && step == "AddFilter" { throw Broken("hook") }
    }
}

final class AddTwicePipeline: Pipeline, @unchecked Sendable {
    override init() {
        super.init()
        addFilter(AddFilter())
        addFilter(AddFilter())
    }
}
