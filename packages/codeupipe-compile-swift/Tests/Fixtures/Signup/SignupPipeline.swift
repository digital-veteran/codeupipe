// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Gives the value after another task had its turn.
func later<T: Sendable>(_ value: T) async -> T {
    await Task.yield()
    return value
}

struct SignupError: Error, CustomStringConvertible {
    let description: String
}

struct LookUpFilter: AsyncFilter {
    let plan: String

    func call(_ payload: inout Payload) async throws {
        guard let name = payload.get("name")?.string else { throw SignupError(description: "no name") }
        payload.insert("plan", await later(plan) + " for " + name)
        if payload.has("cancel") { throw CancellationError() }
    }
}

struct CountFilter: Filter {
    func call(_ payload: inout Payload) {
        payload.insert("count", (payload.get("count")?.number ?? 0) + 1)
    }
}

struct SendTap: AsyncTap {
    func observe(_ payload: Payload) async throws {
        throw SignupError(description: "not sent to " + (await later(payload.get("name")?.string) ?? "nobody"))
    }
}

final class DetailsPipeline: Pipeline, @unchecked Sendable {
    override init() {
        super.init()
        addFilter(CountFilter())
        addFilter(LookUpFilter(plan: "basic"))
    }
}

struct GuardHook: AsyncHook {
    func before(_ step: String, _ payload: Payload) async throws {
        if await later(step) == "" && payload.has("blocked") { throw SignupError(description: "blocked") }
    }
}

struct QuietHook: Hook {
    func after(_ step: String, _ payload: Payload) throws {
        if step == "never" { throw SignupError(description: step) }
    }
}

public final class SignupPipeline: Pipeline, @unchecked Sendable {
    public override init() {
        super.init()
        useHook(GuardHook())
        useHook(QuietHook())
        addFilter(CountFilter())
        addTap(SendTap())
        addValve(KeyPredicate("vip"), LookUpFilter(plan: "gold"))
        addPipeline(DetailsPipeline())
    }
}
