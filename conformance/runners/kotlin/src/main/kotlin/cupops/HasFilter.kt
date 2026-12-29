// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Filter
import codeupipe.Payload

class HasFilter(private val key: String, private val to: String) : Filter {
    override fun call(payload: Payload) {
        payload.insert(to, payload.has(key))
    }
}
