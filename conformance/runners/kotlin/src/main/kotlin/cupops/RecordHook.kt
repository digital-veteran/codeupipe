// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Hook
import codeupipe.Payload

class RecordHook(private val events: MutableList<Pair<String, String>>) : Hook {
    override fun before(step: String, payload: Payload) {
        events.add("before" to step)
    }

    override fun after(step: String, payload: Payload) {
        events.add("after" to step)
    }

    override fun onError(step: String, error: Exception, payload: Payload) {
        events.add("error" to step)
    }
}
