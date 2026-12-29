// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Filter
import codeupipe.Payload

class ToDictFilter(private val to: String) : Filter {
    override fun call(payload: Payload) {
        payload.insert(to, payload.toDict())
    }
}
