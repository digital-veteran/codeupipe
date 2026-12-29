// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Filter
import codeupipe.Payload

class MutateFilter(private val key: String, private val value: Any?) : Filter {
    override fun call(payload: Payload) {
        payload.insert(key, value)
    }
}
