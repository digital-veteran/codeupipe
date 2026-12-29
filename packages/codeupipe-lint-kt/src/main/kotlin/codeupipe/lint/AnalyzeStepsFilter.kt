// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf
import codeupipe.syntax.Range
import codeupipe.syntax.Scanner
import codeupipe.syntax.Type

/**
 * Finds the steps that are not named classes at the top level of a file: CUP-A003, A005, A009.
 *
 * A step is the argument of addFilter, addTap or addPipeline, on any object. The two arguments of addValve are steps too.
 * A name is followed to the value that the same function gave it before the call. A parameter, a property, and the result
 * of another call are not followed.
 *
 * Reads sources. Writes findings.
 */
class AnalyzeStepsFilter : FilterOf<LintRun> {
    /** The code of one function, and the classes that it declares. */
    private class Body(val source: LintSource, val range: Range, val local: List<String>) {
        fun at(index: Int) = source.code.at(index)

        fun after(index: Int) = source.code.after(index)
    }

    private class Verdict(val rule: Rule, val subject: String, val problem: String, val at: Int)

    override fun call(payload: LintRun) {
        for (source in payload.sources) {
            val file = source.declarations
            val code = file.functions.map { it.body } + file.variables.flatMap { listOf(it.value, it.accessors) }
            for (range in code) check(source, range, payload)
            for (type in file.types) check(source, type, payload)
        }
    }

    private fun check(source: LintSource, type: Type, run: LintRun) {
        val functions = (type.functions + type.constructors).map { it.body }
        val variables = type.variables.flatMap { listOf(it.value, it.accessors) }
        for (range in functions + variables + type.initializers) check(source, range, run)
        for (inner in type.types) check(source, inner, run)
    }

    private fun check(source: LintSource, range: Range?, run: LintRun) {
        if (range == null || range.isEmpty) return
        val scanner = Scanner(source.code)
        val local = scanner.typesIn(range)
        for (type in local) check(source, type, run)
        val body = Body(source, range, local.map { it.name })
        for (i in range.indices) {
            val nouns = CALLS[body.at(i).text] ?: continue
            // The code of a local class is checked above.
            if (!body.at(i + 1).at("(") || local.any { i in it.all }) continue
            val given = scanner.split(Range(i + 2, source.code.pair(i + 1)))
            for ((noun, argument) in nouns.zip(given)) {
                val value = if (body.at(argument.first + 1).at("=")) Range(argument.first + 2, argument.last) else argument
                val verdict = classify(body, value, i, 0) ?: continue
                if (verdict.rule == Rule.A005 && noun != "Pipeline") continue
                val what = "${if (noun == "Pipeline") "Step" else noun} `${verdict.subject}` ${verdict.problem}"
                run.findings += verdict.rule.finding(source.code, verdict.at, what, body.at(i).line)
            }
        }
    }

    // What is wrong with a value as a step, if anything. A name is looked up before the token at from.
    private fun classify(body: Body, value: Range, from: Int, depth: Int): Verdict? {
        if (depth > 8 || value.isEmpty) return null
        val subject = body.source.code.line(value)
        if (body.at(value.first).at("object")) {
            return Verdict(Rule.A009, subject.substringBefore(" {"), "is an object expression, which has no name", value.first)
        }
        if (value.size == 1) return if (body.at(value.first).isWord) follow(body, value.first, from, depth) else null
        var name = value.first
        while (name + 2 < value.last && body.at(name + 1).at(".") && body.at(name + 2).isWord) name += 2
        var i = name + 1
        if (body.at(i).at("<")) i = Scanner(body.source.code).afterAngles(i)
        if (!body.at(i).at("(") || !isSame(body, Range(body.after(i), value.last))) return null
        val text = body.at(name).text
        return when {
            text in body.local && name == value.first ->
                Verdict(Rule.A003, subject, "is of a class that is declared in a function", value.first)
            text == "Pipeline" || text == "PipelineOf" ->
                Verdict(Rule.A005, subject, "is a plain Pipeline, nested as a step", value.first)
            else -> null
        }
    }

    // What comes after a call gives the same object: nothing, .apply { .. } or .also { .. }.
    private fun isSame(body: Body, rest: Range): Boolean {
        var i = rest.first
        while (i < rest.last) {
            if (!body.at(i).at(".") || !body.at(i + 1).at("apply", "also") || !body.at(i + 2).at("{")) return false
            i = body.after(i + 2)
        }
        return true
    }

    // The value that a name was given last, before the token at from.
    private fun follow(body: Body, name: Int, from: Int, depth: Int): Verdict? {
        val wanted = body.at(name).text
        var i = from - 1
        while (i >= body.range.first) {
            if (body.at(i).at("}") && !body.at(body.source.code.pair(i)).at("\${")) {
                // A block that has ended: its names are not seen here.
                i = body.source.code.pair(i) - 1
                continue
            }
            val assigned = body.at(i).at(wanted) && !body.at(i - 1).at(".", "?.")
            if (assigned && body.at(i + 1).at("->", ",")) return null
            var equals = i + 1
            if (assigned && body.at(i - 1).at("val", "var")) while (equals < from && !body.at(equals).at("=", "\n", ";")) equals++
            if (assigned && equals < from && body.at(equals).at("=")) {
                val value = Range(equals + 1, Scanner(body.source.code).afterExpression(equals + 1, from))
                val found = classify(body, value, i, depth + 1) ?: return null
                return Verdict(found.rule, wanted, found.problem, name)
            }
            i--
        }
        return null
    }

    private companion object {
        val CALLS = mapOf(
            "addFilter" to listOf("Step"),
            "addTap" to listOf("Step"),
            "addPipeline" to listOf("Pipeline"),
            "addValve" to listOf("Predicate", "Step"),
        )
    }
}
