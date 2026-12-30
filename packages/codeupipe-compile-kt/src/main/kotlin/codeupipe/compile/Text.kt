// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Kind
import codeupipe.syntax.Range
import codeupipe.syntax.Token

/** The text of a string that has no value in it, or null for another token. */
// cup: allow-plain shared by the Filters: it reads a string of Kotlin
fun textOf(token: Token): String? {
    if (token.kind != Kind.STRING) return null
    // $$"a$b": a value starts with two dollars.
    val text = token.text.trimStart('$')
    if (text.startsWith("\"\"\"")) return text.substring(3, text.length - 3)
    val out = StringBuilder()
    val inside = text.substring(1, text.length - 1)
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

/** The text that a range is: a string, or a constant of the files that is a string: "TOTAL", "shop.steps.TOTAL", "Keys.TOTAL". */
// cup: allow-plain shared by the Filters: it follows a constant to its text
fun SourceIndex.textIn(file: SourceFile, range: Range, depth: Int = 0): String? {
    if (range.isEmpty || depth > 8) return null
    if (range.size == 1) textOf(file.code.at(range.first))?.let { return it }
    val name = range.indices.all { i -> if ((i - range.first) % 2 == 0) file.code.at(i).isWord else file.code.at(i).at(".") }
    if (!name) return null
    val first = packageAt(file, range.first).last
    val packageName = packageBefore(file, first).takeIf { first > range.first }
    val last = file.code.at(range.last - 1).text
    if (range.last - first == 3) {
        val owner = type(file.code.at(first).text, file, packageName) ?: return null
        val shared = if (owner.declared.keyword == "object") listOf(owner.declared) else owner.declared.types.filter { "companion" in it.modifiers }
        val constant = shared.flatMap { it.variables }.firstOrNull { it.name == last && it.isConstant } ?: return null
        // Another name there can be one of the object, so only a string is read.
        return if (constant.value.size == 1) textOf(owner.file.code.at(constant.value.first)) else null
    }
    if (range.last - first != 1) return null
    val constant = variable(last, file, packageName) ?: return null
    return if (constant.declared.isConstant) textIn(constant.file, constant.declared.value, depth + 1) else null
}
