// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/** A file, as tokens. The last token is of the kind END. */
class Source(
    val path: String,
    val text: String,
    val tokens: List<Token>,
    /** The index of the token that closes the bracket, or the string with values, at an index; and the other way round. */
    val pairs: Map<Int, Int>,
    val comments: List<Comment>,
) {
    fun at(index: Int): Token = if (index in tokens.indices) tokens[index] else tokens.last()

    fun pair(index: Int): Int = pairs.getValue(index)

    /** The index after a token, or after the bracket or the string that starts there. */
    fun after(index: Int): Int = maxOf(pairs[index] ?: index, index) + 1

    /** There is a new line before the token. */
    fun startsLine(index: Int): Boolean = index == 0 || at(index).line > lastLine(index - 1)

    // A text of more than one line ends on a later line than it starts.
    private fun lastLine(index: Int): Int = at(index).line + at(index).text.count { it == '\n' }

    /** The code of a range, as it is in the file. */
    fun code(range: Range): String = if (range.isEmpty) "" else text.substring(at(range.first).offset, at(range.last - 1).end)

    /** The code of a range in one line, with each run of white space made to one space. */
    fun line(range: Range): String = buildString {
        for (i in range.indices) {
            if (i > range.first && at(i).offset > at(i - 1).end) append(' ')
            append(at(i).text)
        }
    }
}
