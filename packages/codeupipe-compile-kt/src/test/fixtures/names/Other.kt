// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package names.other

import codeupipe.Filter
import codeupipe.Payload

private const val MARK = "other mark"

class MarkFilter : Filter {
    override fun call(payload: Payload) {
        payload.insert(MARK, "too")
    }
}
