// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/** Reads JSON, in the shapes of a Payload: null, Boolean, Double, String, List and Map. A key two times is an error. */
class JsonReader private constructor(private val text: String) {
    private var at = 0

    private fun fail(message: String): Nothing = throw IllegalArgumentException("$message at character $at")

    private fun space() {
        while (at < text.length && text[at] in " \t\r\n") at++
    }

    private fun take(c: Char): Boolean {
        space()
        val found = at < text.length && text[at] == c
        if (found) at++
        return found
    }

    private fun need(c: Char) {
        if (!take(c)) fail("'$c' is missing")
    }

    // cup: allow-plain a reader of characters
    private fun value(): Any? {
        space()
        return when (text.getOrNull(at)) {
            null -> fail("the text ends too early")
            '"' -> string()
            '[' -> list()
            '{' -> map()
            else -> word()
        }
    }

    // cup: allow-plain a reader of characters
    private fun word(): Any? {
        val start = at
        while (at < text.length && (text[at].isLetterOrDigit() || text[at] in "+-.")) at++
        return when (val word = text.substring(start, at)) {
            "null" -> null
            "true" -> true
            "false" -> false
            else -> if (NUMBER.matches(word)) word.toDouble() else fail("'$word' is not a value")
        }
    }

    private fun list(): List<Any?> {
        need('[')
        val items = ArrayList<Any?>()
        if (take(']')) return items
        do items.add(value()) while (take(','))
        need(']')
        return items
    }

    // cup: allow-plain a reader of characters
    private fun map(): Map<String, Any?> {
        need('{')
        val items = LinkedHashMap<String, Any?>()
        if (take('}')) return items
        do {
            space()
            if (text.getOrNull(at) != '"') fail("a key is missing")
            val key = string()
            if (key in items) fail("the key \"$key\" is there two times")
            need(':')
            items[key] = value()
        } while (take(','))
        need('}')
        return items
    }

    // cup: allow-plain a reader of characters
    private fun string(): String {
        val out = StringBuilder()
        at++
        while (true) {
            val c = text.getOrNull(at++) ?: fail("a string has no end")
            when {
                c == '"' -> return out.toString()
                c < ' ' -> fail("a string has a control character")
                c == '\\' -> out.append(escaped())
                else -> out.append(c)
            }
        }
    }

    // cup: allow-plain a reader of characters
    private fun escaped(): Char = when (val c = text.getOrNull(at++)) {
        '"', '\\', '/' -> c
        'b' -> '\b'
        'f' -> '\u000c'
        'n' -> '\n'
        'r' -> '\r'
        't' -> '\t'
        'u' -> {
            val code = text.drop(at).take(4)
            at += 4
            if (!HEX.matches(code)) fail("'\\u$code' is not a character")
            code.toInt(16).toChar()
        }
        else -> fail("'\\$c' is not an escape")
    }

    companion object {
        private val NUMBER = Regex("-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][+-]?[0-9]+)?")
        private val HEX = Regex("[0-9a-fA-F]{4}")

        fun read(text: String): Any? {
            val reader = JsonReader(text)
            val value = reader.value()
            reader.space()
            if (reader.at < text.length) reader.fail("there is more text")
            return value
        }
    }
}
