// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Payload
import codeupipe.Predicate

class TruthyPredicate(private val key: String) : Predicate {
    override fun test(payload: Payload): Boolean = when (val value = payload.get(key)) {
        null -> false
        is Boolean -> value
        is Double -> value != 0.0
        is String -> value.isNotEmpty()
        is List<*> -> value.isNotEmpty()
        is Map<*, *> -> value.isNotEmpty()
        else -> true
    }
}
