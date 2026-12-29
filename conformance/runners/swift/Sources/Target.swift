// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Where the steps of a case go, so that one builder and one report serve run and run_async.
///
/// With mixed, the steps are async and sync in turn, the first one async, so that the cases cover both and their mix.
final class Target: @unchecked Sendable {
    let mixed: Bool
    let pipeline = NestedPipeline()
    private var added = 0

    init(mixed: Bool) { self.mixed = mixed }

    private func nextWaits() -> Bool {
        added += 1
        return mixed && added % 2 == 1
    }

    // cup: allow-plain an edge of the runner: it adds the steps of a case
    func add(filter: any Filter, waits: Bool) {
        let again = mixed && filter is RunAgainFilter
        if nextWaits() || waits || again { pipeline.addFilter(awaited(filter)) } else { pipeline.addFilter(filter) }
    }

    // cup: allow-plain an edge of the runner: it adds the steps of a case
    func add(predicate: any Predicate, filter: any Filter) {
        if nextWaits() { pipeline.addValve(predicate, awaited(filter)) } else { pipeline.addValve(predicate, filter) }
    }

    // cup: allow-plain an edge of the runner: it adds the steps of a case
    func add(tap: any Tap) {
        if nextWaits() { pipeline.addTap(AwaitedTap(tap: tap)) } else { pipeline.addTap(tap) }
    }

    // cup: allow-plain an edge of the runner: a run inside of an async run is async too
    private func awaited(_ filter: any Filter) -> any AsyncFilter {
        guard let again = filter as? RunAgainFilter else { return AwaitedFilter(filter: filter) }
        return AwaitedRunAgainFilter(sink: again.sink, input: again.input)
    }

    // cup: allow-plain an edge of the runner
    func run(_ input: Payload, state: inout State) async throws -> Payload {
        mixed ? try await pipeline.runAsync(input, state: &state) : try pipeline.run(input, state: &state)
    }

    /// With no state from the caller.
    // cup: allow-plain an edge of the runner
    func run(_ input: Payload) async throws -> Payload {
        mixed ? try await pipeline.runAsync(input) : try pipeline.run(input)
    }
}
