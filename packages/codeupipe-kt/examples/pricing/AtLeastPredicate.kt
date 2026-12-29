// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricing

import codeupipe.Payload
import codeupipe.Predicate

/** Is the number at the key as large as the minimum? */
class AtLeastPredicate(private val key: String, private val minimum: Double) : Predicate {
    override fun test(payload: Payload): Boolean = (payload.get(key) as? Double ?: 0.0) >= minimum
}
