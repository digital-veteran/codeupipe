// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf

/**
 * Finds each primitive after the first in a file: CUP-I005. A file of tests is not checked.
 *
 * Reads sources. Writes findings.
 */
class AnalyzePrimitivesPerFileFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        for (source in payload.sources.filter { !it.isTest }) {
            val first = source.primitives.firstOrNull() ?: continue
            for (other in source.primitives.drop(1)) {
                val what = "${other.role} `${other.type.name}` shares this file with ${first.role} `${first.type.name}`"
                payload.findings += Rule.I005.finding(source.code, other.type.nameAt, what)
            }
        }
    }
}
