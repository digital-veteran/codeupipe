// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Filter
import codeupipe.Payload

class ForkFilter(private val key: String, private val value: Any?, private val to: String) : Filter {
    override fun call(payload: Payload) {
        val copied = payload.copy()
        copied.insert(key, value)
        payload.insert(to, copied.toDict())
    }
}
