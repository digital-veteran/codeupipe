// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// A Filter as an async one, which waits first.
struct AwaitedFilter: AsyncFilter {
    let filter: any Filter

    func call(_ payload: inout Payload) async throws {
        await Task.yield()
        try filter.call(&payload)
    }
}
