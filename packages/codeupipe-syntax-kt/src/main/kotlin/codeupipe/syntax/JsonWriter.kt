// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/** Writes the values that [JsonReader] reads. The keys of a map keep their order. */
object JsonWriter {
    fun write(value: Any?): String = StringBuilder().also { write(value, it) }.toString()

    // cup: allow-plain a writer of a tree
    private fun write(value: Any?, out: StringBuilder) {
        when (value) {
            null, is Boolean -> out.append(value)
            is Number -> out.append(value.toString().removeSuffix(".0"))
            is String -> quote(value, out)
            is Iterable<*> -> {
                out.append('[')
                value.forEachIndexed { i, item ->
                    if (i > 0) out.append(", ")
                    write(item, out)
                }
                out.append(']')
            }
            is Map<*, *> -> {
                out.append('{')
                value.entries.forEachIndexed { i, (key, item) ->
                    if (i > 0) out.append(", ")
                    quote(key.toString(), out)
                    out.append(": ")
                    write(item, out)
                }
                out.append('}')
            }
            else -> throw IllegalArgumentException("not a value of JSON: ${value.javaClass.name}")
        }
    }

    // cup: allow-plain a writer of characters
    private fun quote(text: String, out: StringBuilder) {
        out.append('"')
        for (c in text) {
            when {
                c == '"' || c == '\\' -> out.append('\\').append(c)
                c == '\n' -> out.append("\\n")
                c < ' ' || c.isSurrogate() -> out.append("\\u%04x".format(c.code))
                else -> out.append(c)
            }
        }
        out.append('"')
    }
}
