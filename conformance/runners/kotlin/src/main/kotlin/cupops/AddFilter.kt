// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Filter
import codeupipe.Payload

class AddFilter(private val key: String, private val by: Double) : Filter {
    override fun call(payload: Payload) {
        payload.insert(key, payload.get(key, 0.0) as Double + by)
    }
}
