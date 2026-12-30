package pricing

import codeupipe.Payload
import codeupipe.Tap

/** Prints the data as it goes by. */
class AuditTap : Tap {
    override fun observe(payload: Payload) {
        println("audit: ${payload.toDict().toSortedMap()}")
    }
}
