// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.AsyncTap
import codeupipe.Payload
import codeupipe.Tap

/** A Tap as an async one, which waits first. */
class AwaitedTap(private val tap: Tap) : AsyncTap {
    override suspend fun observe(payload: Payload) {
        yieldOnce()
        tap.observe(payload)
    }
}
