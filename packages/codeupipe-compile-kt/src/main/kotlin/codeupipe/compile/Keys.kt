// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

/** The type of a key of the data: that of each value that the steps write or read, when it is one type. */
enum class KeyKind(val type: String) { NUMBER("Double"), BOOLEAN("Boolean"), STRING("String"), ANY("Any") }

class Key(val name: String, val field: String) {
    val seen = HashSet<KeyKind>()

    /** A key that is only tested or removed is ANY, too. */
    val kind: KeyKind get() = seen.singleOrNull() ?: KeyKind.ANY
    val isTyped: Boolean get() = kind != KeyKind.ANY

    /** The value of the field when the key is absent. A key that is not typed can have a null value. */
    // cup: allow-plain part of TypeKeysFilter: the keys of the data
    val absent: String get() = if (isTyped) "null" else "Absent"
}

/** The keys of the data, in the order in which the steps name them. */
class Keys {
    private val keys = LinkedHashMap<String, Key>()

    val all: Collection<Key> get() = keys.values

    fun at(name: String): Key = keys.getOrPut(name) { Key(name, fieldOf(name)) }

    // A key can be any text, and a field is a name of Kotlin.
    // cup: allow-plain part of TypeKeysFilter: the keys of the data
    private fun fieldOf(name: String): String {
        var out = name.map { if (it in 'a'..'z' || it in 'A'..'Z' || it in '0'..'9') it else '_' }.joinToString("")
        if (out.isEmpty() || out[0].isDigit() || out[0] == '_' || out.startsWith("cup")) out = "key_$out"
        if (out in WORDS) out += "_"
        val used = keys.values.map { accessorOf(it.field) }
        return if (accessorOf(out) !in used) out else generateSequence(2) { it + 1 }.map { "${out}_$it" }.first { accessorOf(it) !in used }
    }

    // "price" and "Price" have one getter in the JVM, and "isOpen" and "open" have one setter.
    private fun accessorOf(field: String): String = field.replace(Regex("^is(?![a-z])"), "").lowercase()

    companion object {
        val WORDS = setOf(
            "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in", "interface", "is", "null",
            "object", "package", "return", "super", "this", "throw", "true", "try", "typealias", "typeof", "val", "var", "when",
            "while",
        )
    }
}
