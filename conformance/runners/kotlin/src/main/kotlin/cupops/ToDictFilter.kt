package cupops

import codeupipe.Filter
import codeupipe.Payload

class ToDictFilter(private val to: String) : Filter {
    override fun call(payload: Payload) {
        payload.insert(to, payload.toDict())
    }
}
