package cupops

import codeupipe.Filter
import codeupipe.Payload

class CopyFilter(private val from: String, private val to: String) : Filter {
    override fun call(payload: Payload) {
        payload.insert(to, payload.get(from))
    }
}
