// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// A Tap as an async one, which waits first.
struct AwaitedTap: AsyncTap {
    let tap: any Tap

    func observe(_ payload: Payload) async throws {
        await Task.yield()
        try tap.observe(payload)
    }
}
