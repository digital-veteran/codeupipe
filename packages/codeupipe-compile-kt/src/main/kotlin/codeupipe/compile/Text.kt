// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Kind
import codeupipe.syntax.Range
import codeupipe.syntax.Token

/** The text of a string that has no value in it, or null for another token. */
// cup: allow-plain shared by the Filters: it reads a string of Kotlin
fun textOf(token: Token): String? {
    if (token.kind != Kind.STRING) return null
    if (token.text.startsWith("\"\"\"")) return token.text.removeSurrounding("\"\"\"")
    val out = StringBuilder()
    val inside = token.text.substring(1, token.text.length - 1)
    var i = 0
    while (i < inside.length) {
        if (inside[i] != '\\') {
            out.append(inside[i++])
            continue
        }
        when (val c = inside[i + 1]) {
            'n' -> out.append('\n')
            't' -> out.append('\t')
            'r' -> out.append('\r')
            'b' -> out.append('\b')
            'u' -> {
                out.append(inside.substring(i + 2, i + 6).toInt(16).toChar())
                i += 4
            }
            else -> out.append(c)
        }
        i += 2
    }
    return out.toString()
}

/** A text as a string of Kotlin. */
// cup: allow-plain shared by the Filters: it writes a string of Kotlin
fun literalOf(text: String): String = text.map { c ->
    when {
        c == '"' || c == '\\' || c == '$' -> "\\$c"
        c == '\n' -> "\\n"
        c < ' ' || c > '~' -> "\\u%04x".format(c.code)
        else -> c.toString()
    }
}.joinToString("", "\"", "\"")

/** The text that a range is: a string, or a constant of the files that is a string. */
// cup: allow-plain shared by the Filters: it follows a constant to its text
fun SourceIndex.textIn(file: SourceFile, range: Range, depth: Int = 0): String? {
    if (range.isEmpty || depth > 8) return null
    if (range.size == 1) textOf(file.code.at(range.first))?.let { return it }
    // "shop.steps.TOTAL"
    val name = range.indices.all { i -> if ((i - range.first) % 2 == 0) file.code.at(i).isWord else file.code.at(i).at(".") }
    if (!name) return null
    val constant = variable(file.code.at(range.last - 1).text) ?: return null
    return if (constant.declared.isConstant) textIn(constant.file, constant.declared.value, depth + 1) else null
}
