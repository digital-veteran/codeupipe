// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/** Reads the text of a Kotlin file as tokens. */
class Tokenizer private constructor(private val path: String, private val text: String) {
    private val tokens = ArrayList<Token>()
    private val pairs = HashMap<Int, Int>()
    private val comments = ArrayList<Comment>()
    private val open = ArrayDeque<Int>()
    private var at = 0
    private var line = 1
    private var lineStart = 0

    // cup: allow-plain a reader of characters
    private fun read(): Source {
        if (text.startsWith("#!")) while (at < text.length && text[at] != '\n') at++
        while (at < text.length) next()
        open.lastOrNull()?.let { fail("'${tokens[it].text}' is not closed", tokens[it]) }
        add(Kind.END, at)
        return Source(path, text, tokens, pairs, comments)
    }

    // cup: allow-plain a reader of characters
    private fun next() {
        val c = text[at]
        when {
            c == '\n' -> newLine()
            c.isWhitespace() -> at++
            text.startsWith("//", at) -> comment(lineEnd())
            text.startsWith("/*", at) -> comment(blockEnd())
            c == '"' -> string()
            c == '\'' -> character()
            c == '`' -> add(Kind.WORD, end("`", at + 1, "a name in backticks"))
            c.isDigit() -> add(Kind.NUMBER, numberEnd())
            c.isLetter() || c == '_' -> word()
            else -> symbol()
        }
    }

    private fun newLine() {
        at++
        line++
        lineStart = at
    }

    // Moves to the end of a part, over its lines.
    // cup: allow-plain a reader of characters
    private fun moveTo(end: Int) {
        while (at < end) if (text[at] == '\n') newLine() else at++
    }

    private fun fail(message: String, token: Token): Nothing = throw SyntaxError(message, token.line, token.col)

    private fun fail(message: String): Nothing = throw SyntaxError(message, line, at - lineStart + 1)

    private fun add(kind: Kind, end: Int): Int {
        tokens.add(Token(kind, text.substring(at, end), at, line, at - lineStart + 1))
        moveTo(end)
        return tokens.size - 1
    }

    private fun lineEnd(): Int = text.indexOf('\n', at).let { if (it < 0) text.length else it }

    private fun end(mark: String, from: Int, what: String): Int {
        val found = text.indexOf(mark, from)
        if (found < 0) fail("$what is not closed")
        return found + mark.length
    }

    // A comment can have a comment in it.
    // cup: allow-plain a reader of characters
    private fun blockEnd(): Int {
        var depth = 0
        var i = at
        while (i < text.length) {
            when {
                text.startsWith("/*", i) -> depth++
                text.startsWith("*/", i) -> depth--
                else -> {
                    i++
                    continue
                }
            }
            i += 2
            if (depth == 0) return i
        }
        fail("a comment is not closed")
    }

    private fun comment(end: Int) {
        val alone = text.substring(lineStart, at).isBlank()
        comments.add(Comment(text.substring(at, end).trimEnd('\r'), line, at - lineStart + 1, alone))
        moveTo(end)
    }

    private fun wordEnd(from: Int): Int {
        var end = from
        while (end < text.length && (text[end].isLetterOrDigit() || text[end] == '_')) end++
        return end
    }

    private fun word() {
        val end = wordEnd(at)
        val safe = end - at == 2 && text.startsWith("as?", at)
        add(Kind.WORD, if (safe) end + 1 else end)
    }

    // cup: allow-plain a reader of characters
    private fun numberEnd(): Int {
        var end = wordEnd(at)
        val fraction = end + 1 < text.length && text[end] == '.' && text[end + 1].isDigit()
        if (fraction) end = wordEnd(end + 1)
        val hexadecimal = text.startsWith("0x", at, ignoreCase = true)
        val exponent = !hexadecimal && text[end - 1].lowercaseChar() == 'e' && end < text.length && text[end] in "+-"
        return if (exponent) wordEnd(end + 1) else end
    }

    // cup: allow-plain a reader of characters
    private fun character() {
        var end = at + 1
        while (end < text.length && text[end] != '\'' && text[end] != '\n') end += if (text[end] == '\\') 2 else 1
        if (end >= text.length || text[end] != '\'') fail("a character is not closed")
        add(Kind.CHARACTER, end + 1)
    }

    // A string with no value in it is one token. With values, it is its pieces, and the code between them.
    // cup: allow-plain a reader of characters
    private fun string() {
        val raw = text.startsWith("\"\"\"", at)
        val started = Token(Kind.STRING, "\"", at, line, at - lineStart + 1)
        val first = tokens.size
        var end = at + if (raw) 3 else 1
        while (true) {
            if (end >= text.length || (!raw && text[end] == '\n')) fail("a string is not closed", started)
            when {
                !raw && text[end] == '\\' -> end += 2
                text[end] == '$' && isValue(end) -> {
                    value(end)
                    end = at
                }
                raw && text.startsWith("\"\"\"", end) -> {
                    end += 3
                    while (end < text.length && text[end] == '"') end++
                    break
                }
                !raw && text[end] == '"' -> {
                    end++
                    break
                }
                else -> end++
            }
        }
        if (tokens.size == first) {
            add(Kind.STRING, end)
            return
        }
        val last = add(Kind.TEMPLATE, end)
        pairs[first] = last
        pairs[last] = first
    }

    private fun isValue(dollar: Int): Boolean {
        val next = text.getOrNull(dollar + 1) ?: return false
        return next == '{' || next == '_' || next == '`' || next.isLetter()
    }

    // "$name" or "${code}", after the text before it.
    // cup: allow-plain a reader of characters
    private fun value(dollar: Int) {
        if (text[dollar + 1] != '{') {
            add(Kind.TEMPLATE, dollar + 1)
            add(Kind.WORD, if (text[at] == '`') end("`", at + 1, "a name in backticks") else wordEnd(at))
            return
        }
        add(Kind.TEMPLATE, dollar)
        open.addLast(add(Kind.SYMBOL, dollar + 2))
        val depth = open.size
        while (open.size >= depth) {
            if (at >= text.length) fail("'\${' is not closed", tokens[open.last()])
            next()
        }
    }

    // cup: allow-plain a reader of characters
    private fun symbol() {
        val name = SYMBOLS.firstOrNull { text.startsWith(it, at) && !(it.last().isLetter() && wordEnd(at + 1) != at + 3) }
        val index = add(Kind.SYMBOL, at + (name?.length ?: 1))
        when (val c = tokens[index].text) {
            "(", "[", "{" -> open.addLast(index)
            ")", "]", "}" -> {
                val first = open.removeLastOrNull() ?: fail("'$c' closes nothing", tokens[index])
                val wanted = mapOf("(" to ")", "[" to "]", "{" to "}", "\${" to "}").getValue(tokens[first].text)
                if (c != wanted) fail("'$c' is in the place of '$wanted'", tokens[index])
                pairs[first] = index
                pairs[index] = first
            }
        }
    }

    companion object {
        private val SYMBOLS = listOf(
            "===", "!==", "..<", "!in", "!is", "?.", "?:", "::", "->", "==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=",
            "-=", "*=", "/=", "%=", "..", "!!",
        )

        fun read(path: String, text: String): Source = Tokenizer(path, text).read()
    }
}
