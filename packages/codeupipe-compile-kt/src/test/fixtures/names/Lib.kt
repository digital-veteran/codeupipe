// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package names.lib

import codeupipe.Filter
import codeupipe.Payload

const val MARK = "mark"

/** That of names is another. */
const val RATE = "lib rate"

class MarkFilter(private val key: String) : Filter {
    override fun call(payload: Payload) {
        payload.insert(key, true)
        payload.insert(RATE, 1)
    }
}
