// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/** What a token is. A TEMPLATE is a piece of the text of a string that has a value in it: "a ${b} c". */
enum class Kind { WORD, NUMBER, STRING, TEMPLATE, CHARACTER, SYMBOL, END }

/** A token of Kotlin, at a place in its file. */
class Token(val kind: Kind, val text: String, val offset: Int, val line: Int, val col: Int) {
    val end: Int get() = offset + text.length

    fun at(vararg wanted: String): Boolean = kind != Kind.STRING && kind != Kind.TEMPLATE && text in wanted

    val isWord: Boolean get() = kind == Kind.WORD
}

/** alone: there is no code before the comment on its line. */
class Comment(val text: String, val line: Int, val col: Int, val alone: Boolean)

/** A string, a comment or a bracket has no end. */
class SyntaxError(message: String, val line: Int, val col: Int) : Exception(message)
