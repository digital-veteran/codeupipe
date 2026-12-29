// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf

/**
 * Drops the findings of the rules that are switched off (cup.config.json and --disable).
 *
 * Reads disable and findings. Writes findings.
 */
class DropDisabledFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        payload.findings = payload.findings.filter { it.rule.id !in payload.disable }
    }
}
