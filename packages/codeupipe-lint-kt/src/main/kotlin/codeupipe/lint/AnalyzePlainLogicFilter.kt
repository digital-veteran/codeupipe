// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf
import codeupipe.syntax.Range
import codeupipe.syntax.Type

/**
 * Finds logic that is not in a primitive: CUP-I008, a warning.
 *
 * Logic is an if, a when, a for, a while or a do. Logic in a lambda counts for the function around it. "?:", "&&" and "||"
 * are not logic.
 *
 * Flagged, once each: a function, a method of a class that is not a primitive, and the first property of a file or of such
 * a class whose value, getter or setter has logic, or its init block. Not flagged: the code of a primitive, code with no
 * logic, and a file of tests.
 *
 * Reads sources. Writes findings.
 */
class AnalyzePlainLogicFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        for (source in payload.sources.filter { !it.isTest }) {
            val file = source.declarations
            for (function in file.functions.filter { hasLogic(source, it.body) }) {
                val what = "Function `${function.name}` has logic that is not in a primitive"
                payload.findings += Rule.I008.finding(source.code, function.nameAt, what)
            }
            file.variables.firstOrNull { hasLogic(source, it.value) || hasLogic(source, it.accessors) }?.let {
                val what = "Property `${it.name}` has logic that is not in a primitive"
                payload.findings += Rule.I008.finding(source.code, it.nameAt, what)
            }
            for (type in file.types.filter { source.roleOf(it) == null }) check(source, type, payload)
        }
    }

    private fun check(source: LintSource, type: Type, run: LintRun) {
        val flag = { at: Int, what: String ->
            run.findings += Rule.I008.finding(source.code, at, "$what has logic, and `${type.name}` is not a primitive")
        }
        for (method in (type.functions + type.constructors).filter { hasLogic(source, it.body) }) {
            flag(method.nameAt, "Method `${type.name}.${method.name}`")
        }
        type.variables.firstOrNull { hasLogic(source, it.value) || hasLogic(source, it.accessors) }?.let {
            flag(it.nameAt, "Property `${type.name}.${it.name}`")
        }
        type.initializers.firstOrNull { hasLogic(source, it) }?.let { flag(it.first - 2, "The init block of `${type.name}`") }
        for (inner in type.types.filter { source.roleOf(it) == null }) check(source, inner, run)
    }

    private fun hasLogic(source: LintSource, range: Range?): Boolean =
        range != null && range.indices.any { source.code.at(it).at("if", "when", "for", "while", "do") }
}
