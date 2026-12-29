// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf

/**
 * Drops the findings that a comment allows.
 *
 * "// cup: allow-anonymous" allows a CUP-A finding. "allow-state-read", "allow-outside-write", "allow-shared-file",
 * "allow-name" and "allow-plain" allow a CUP-I finding. The comment is on the line of the finding, on the line of the
 * add... call around it, or alone on the line directly above. Any text can follow the marker.
 *
 * Reads findings and sources. Writes findings (kept), suppressed (dropped) and usedMarkers.
 */
class ApplySuppressionsFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        val markers = payload.sources.associate { it.code.path to it.markers }
        val (allowed, kept) = payload.findings.partition { finding ->
            val used = markers[finding.path].orEmpty().filter { allows(it, finding) }
            payload.usedMarkers += used
            used.isNotEmpty()
        }
        payload.suppressed += allowed
        payload.findings = kept
    }

    private fun allows(marker: Marker, finding: Finding): Boolean {
        val near = marker.line == finding.line || marker.line == finding.callLine || (marker.alone && marker.line + 1 == finding.line)
        return near && marker.kind in if (finding.rule.name.startsWith("A")) ANONYMOUS else INSIDE
    }

    private companion object {
        val ANONYMOUS = setOf("allow-anonymous")
        val INSIDE = setOf("allow-state-read", "allow-outside-write", "allow-shared-file", "allow-name", "allow-plain")
    }
}
