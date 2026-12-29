// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf
import codeupipe.syntax.Function
import codeupipe.syntax.Range
import codeupipe.syntax.Scanner
import codeupipe.syntax.Source

/**
 * Finds a Tap, a Predicate or a Hook that writes to its payload: CUP-I004.
 *
 * It flags a call of a write method of the payload, which is the last parameter, and an assignment, ++ or -- of a property
 * of it (payload.bulk = true). A chain of writes is one finding, at its first call. A lambda with a parameter of the same
 * name has another value.
 *
 * Reads sources. Writes findings.
 */
class AnalyzePayloadWritesFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        for (source in payload.sources) {
            for ((step, method) in source.stepMethods("Tap", "Predicate", "Hook")) {
                for (write in writes(source.code, method)) {
                    val what = "${step.role} `${step.type.name}` writes to its payload in `${method.name}`: " +
                        "`${source.code.line(write)}`"
                    payload.findings += Rule.I004.finding(source.code, write.first, what)
                }
            }
        }
    }

    private fun writes(code: Source, method: Function): List<Range> {
        val name = method.parameters.lastOrNull()?.name ?: return emptyList()
        val found = ArrayList<Range>()
        var i = method.body!!.first
        while (i < method.body!!.last) {
            if (code.at(i).at("{") && isOther(code, i, name)) i = code.after(i)
            val token = code.at(i)
            if (token.at("++", "--") && code.at(i + 1).at(name) && code.at(i + 2).at(".")) found.add(Range(i, i + 4))
            if (token.at(name) && !code.at(i - 1).at(".", "?.", "++", "--")) writeAt(code, i, method.body!!)?.let(found::add)
            i++
        }
        return found
    }

    // "payload.insert(..)", "payload.bulk = true", "payload.items[0] += 1", "payload.qty++"
    private fun writeAt(code: Source, start: Int, body: Range): Range? {
        var i = start + 1
        while (code.at(i).at(".", "?.", "!!", "[")) {
            if (code.at(i).at("[", "!!")) {
                i = code.after(i)
                continue
            }
            if (code.at(i + 1).text in WRITES && code.at(i + 2).at("(")) return Range(start, code.after(i + 2))
            i += 2
        }
        return when {
            i == start + 1 -> null
            code.at(i).at("++", "--") -> Range(start, i + 1)
            code.at(i).at("=", "+=", "-=", "*=", "/=", "%=") -> Range(start, Scanner(code).afterExpression(i + 1, body.last))
            else -> null
        }
    }

    // A lambda "{ name -> .. }".
    private fun isOther(code: Source, open: Int, name: String): Boolean {
        var i = open + 1
        var named = false
        while (code.at(i).isWord || code.at(i).at(",", ":", "?", ".")) named = code.at(i++).at(name) || named
        return named && code.at(i).at("->")
    }

    private companion object {
        val WRITES = setOf("insert", "remove", "merge", "withTrace", "stamp")
    }
}
