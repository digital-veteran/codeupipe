package cupops

import codeupipe.Filter
import codeupipe.Payload

class MergeFilter(private val value: Map<String, Any?>) : Filter {
    override fun call(payload: Payload) {
        payload.merge(Payload(value))
    }
}
