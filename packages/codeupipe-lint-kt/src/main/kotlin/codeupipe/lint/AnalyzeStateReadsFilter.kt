// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf
import codeupipe.syntax.Function

/**
 * Finds a Filter or a Predicate that reads the State of a pipeline: CUP-I003.
 *
 * In each method of a Filter or a Predicate, it flags each .state, on any object but the payload, and each use of a
 * property of the class whose type is State. A Tap and a Hook are not checked.
 *
 * Reads sources. Writes findings.
 */
class AnalyzeStateReadsFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        for (source in payload.sources) {
            for ((step, method) in source.stepMethods("Filter", "Predicate")) {
                for (at in reads(source, step, method)) {
                    val read = (if (source.code.at(at).at("state")) "." else "") + source.code.at(at).text
                    val what = "${step.role} `${step.type.name}` reads the State of a pipeline in `${method.name}`: `$read`"
                    payload.findings += Rule.I003.finding(source.code, at, what)
                }
            }
        }
    }

    private fun reads(source: LintSource, step: Primitive, method: Function): List<Int> {
        val code = source.code
        val own = step.type.parameters.filter { it.property }.map { it.name to it.type } +
            step.type.variables.map { it.name to it.type }
        val states = own.filter { (_, type) -> code.code(type).removeSuffix("?").substringAfterLast('.') == "State" }.map { it.first }
        val payload = method.parameters.lastOrNull()?.name
        return method.body!!.indices.filter { i ->
            val member = code.at(i - 1).at(".", "?.")
            when {
                code.at(i).at("state") && member -> !code.at(i + 1).at("(") && !code.at(i - 2).at(payload ?: "")
                else -> code.at(i).isWord && code.at(i).text in states && (!member || code.at(i - 2).at("this"))
            }
        }
    }
}
