// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.AsyncHook
import codeupipe.Hook
import codeupipe.Payload

/** A Hook as an async one, which waits first. */
class AwaitedHook(private val hook: Hook) : AsyncHook {
    override suspend fun before(step: String, payload: Payload) {
        yieldOnce()
        hook.before(step, payload)
    }

    override suspend fun after(step: String, payload: Payload) {
        yieldOnce()
        hook.after(step, payload)
    }

    override suspend fun onError(step: String, error: Exception, payload: Payload) {
        yieldOnce()
        hook.onError(step, error, payload)
    }
}
