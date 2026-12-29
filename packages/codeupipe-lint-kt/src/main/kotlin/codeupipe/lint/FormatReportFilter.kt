// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf

/**
 * Gives the findings as sorted report lines, and the exit code.
 *
 * A warning is in the report and is counted apart. It does not make the exit code 1, unless the run is strict.
 *
 * Reads findings, suppressed, errors and strict. Writes findings (sorted), report, errorReport and exitCode.
 */
class FormatReportFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        payload.findings = payload.findings.sortedWith(compareBy({ it.path }, { it.line }, { it.col }, { it.rule.id }))
        val warnings = payload.findings.count { it.rule.warning }
        val real = payload.findings.size - warnings
        val counted = { count: Int, noun: String -> "$count $noun${if (count == 1) "" else "s"}" }
        payload.report = payload.findings.joinToString("") { it.format() + "\n" } +
            (if (real == 0) "No findings" else counted(real, "finding")) +
            (if (payload.suppressed.isEmpty()) "" else " (${payload.suppressed.size} suppressed)") + "." +
            (if (warnings == 0) "" else " ${counted(warnings, "warning")}.")
        payload.errorReport = payload.errors.joinToString("") { "error: $it\n" }
        payload.exitCode = when {
            payload.errors.isNotEmpty() -> 2
            real > 0 || (warnings > 0 && payload.strict) -> 1
            else -> 0
        }
    }
}
