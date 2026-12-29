// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Foundation

/// Keeps the State of the run that started last, once it has ended. Runs can end in another order.
final class Runs: @unchecked Sendable {
    private let lock = NSLock()
    private var started = 0
    private var kept = (ticket: 0, state: State())

    var last: State { lock.withLock { kept.state } }

    func start() -> Int {
        lock.withLock {
            started += 1
            return started
        }
    }

    func end(_ ticket: Int, _ state: State) {
        lock.withLock {
            if ticket > kept.ticket { kept = (ticket, state) }
        }
    }
}
