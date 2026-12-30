package cupops

import codeupipe.Filter
import codeupipe.Payload

class RemoveFilter(private val key: String) : Filter {
    override fun call(payload: Payload) {
        payload.remove(key)
    }
}
