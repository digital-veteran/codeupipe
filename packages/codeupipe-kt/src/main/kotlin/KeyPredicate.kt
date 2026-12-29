// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/**
 * KeyPredicate is true when the Payload has the key and its value has the type. With no type the key is only there, also
 * with a null value.
 *
 *     KeyPredicate("price", KeyType.NUMBER)
 *
 * It is the one Predicate that the library has. A tool can read which key it is about, which it cannot do for a
 * Predicate of your own.
 */
class KeyPredicate(val key: String, val type: KeyType = KeyType.ANY) : Predicate {
    override fun test(payload: Payload): Boolean {
        val value = payload.get(key)
        return when (type) {
            KeyType.ANY -> payload.has(key)
            KeyType.NULL -> value == null && payload.has(key)
            KeyType.BOOLEAN -> value is Boolean
            KeyType.NUMBER -> value is Double
            KeyType.STRING -> value is String
            KeyType.LIST -> value is List<*>
            KeyType.MAP -> value is Map<*, *>
        }
    }
}
