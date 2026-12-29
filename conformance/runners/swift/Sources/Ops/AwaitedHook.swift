// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// RecordHook as an async one, which waits first.
struct AwaitedHook: AsyncHook {
    let sink: Sink

    func before(_ step: String, _ payload: Payload) async {
        await Task.yield()
        sink.events.append(("before", step))
    }

    func after(_ step: String, _ payload: Payload) async {
        await Task.yield()
        sink.events.append(("after", step))
    }

    func onError(_ step: String, _ error: any Error, _ payload: Payload) async {
        await Task.yield()
        sink.events.append(("error", step))
    }
}
