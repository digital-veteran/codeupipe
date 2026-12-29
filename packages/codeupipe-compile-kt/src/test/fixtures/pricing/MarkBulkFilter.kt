// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricing

import codeupipe.Filter
import codeupipe.Payload

/** Marks the order as a bulk order. */
class MarkBulkFilter : Filter {
    override fun call(payload: Payload) {
        payload.insert("bulk", true)
    }
}
