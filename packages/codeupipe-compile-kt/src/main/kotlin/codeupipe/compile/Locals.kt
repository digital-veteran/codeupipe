// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Range

/**
 * The tokens in a range that declare a name: "val rate", "val (key, n)", "for (key in ..)", "{ key, n -> }", a parameter, or
 * a local function. Such a name hides the same name of the class and of the files.
 */
fun SourceFile.locals(range: Range): Set<Int> = range.indices.filterTo(HashSet()) { declares(it, range) }

/** The names that a range declares. */
fun SourceFile.localNames(range: Range): Set<String> = locals(range).mapTo(HashSet()) { code.at(it).text }

// cup: allow-plain shared by the Filters: it reads the shape of the code
private fun SourceFile.declares(i: Int, range: Range): Boolean {
    val before = code.at(i - 1)
    val after = code.at(i + 1)
    return when {
        !code.at(i).isWord || before.at(".", "?.", "::") -> false
        before.at("val", "var", "fun", "class", "object", "interface") || after.at(":") -> true
        before.at(">") -> (maxOf(range.first, i - 40) until i).any { code.at(it).at("fun", "val", "var") && scanner.afterAngles(it + 1) == i }
        after.at("in") -> before.at("(") && code.at(i - 2).at("for")
        after.at("->", ",", ")") -> inDeclaringList(i, range)
        else -> false
    }
}

// The name is in the list of "val (a, b)", of "for ((a, b) in ..)", or of "{ a, (b, c) -> }".
// cup: allow-plain shared by the Filters: it reads the shape of the code
private fun SourceFile.inDeclaringList(from: Int, range: Range): Boolean {
    var i = from - 1
    while (i >= range.first && !code.at(i).at("(", "{")) {
        val listed = code.at(i).isWord || code.at(i).at(",", ":", ".", "?", "<", ">", "*", ")")
        if (!listed) return false
        i = if (code.at(i).at(")")) code.pair(i) - 1 else i - 1
    }
    if (i < range.first) return false
    if (code.at(i).at("{")) return isLambdaHead(i, range)
    if (code.at(i - 1).at("val", "var") || (code.at(i - 1).at("(") && code.at(i - 2).at("for"))) return true
    return code.at(i - 1).at("{", ",") && inDeclaringList(i, range)
}

// cup: allow-plain shared by the Filters: it reads the shape of the code
private fun SourceFile.isLambdaHead(brace: Int, range: Range): Boolean {
    var i = brace + 1
    while (i < range.last) {
        if (code.at(i).at("->")) return true
        if (!code.at(i).isWord && !code.at(i).at(",", ":", ".", "?", "<", ">", "*", "(")) return false
        i = code.after(i)
    }
    return false
}
