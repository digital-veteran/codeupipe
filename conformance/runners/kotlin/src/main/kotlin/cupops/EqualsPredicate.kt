// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Payload
import codeupipe.Predicate

class EqualsPredicate(private val key: String, private val value: Any?) : Predicate {
    override fun test(payload: Payload): Boolean = payload.get(key) == value
}
