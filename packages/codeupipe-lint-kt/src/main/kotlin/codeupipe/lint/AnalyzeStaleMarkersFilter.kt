// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf

/**
 * Finds a "cup: allow-..." comment that allowed no finding: CUP-I009, a warning.
 *
 * A comment stays when the code that it was for is gone or has moved, or when its kind has a spelling error.
 *
 * Reads sources and usedMarkers (from ApplySuppressionsFilter). Writes findings.
 */
class AnalyzeStaleMarkersFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        for (source in payload.sources) {
            for (marker in source.markers.filter { it !in payload.usedMarkers }) {
                val what = "The comment `cup: ${marker.kind}` allows nothing"
                payload.findings += Rule.I009.finding(source.code.path, marker.line, marker.col, what)
            }
        }
    }
}
