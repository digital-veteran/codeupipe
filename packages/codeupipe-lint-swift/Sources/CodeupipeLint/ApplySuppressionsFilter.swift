// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Drops the findings that a comment allows.
///
/// "// cup: allow-anonymous" allows a CUP-A finding. "allow-state-read", "allow-shared-file", "allow-name" and "allow-plain"
/// allow a CUP-I finding. The comment is on the line of the finding, on the line of the add... call around it, or alone on
/// the line directly above. Any text can follow the marker.
///
/// Reads findings and sources. Writes findings (kept), suppressed (dropped) and usedMarkers.
struct ApplySuppressionsFilter: FilterOf {
    func call(_ run: inout LintRun) {
        let markers = Dictionary(grouping: run.sources.flatMap(\.markers), by: \.path)
        var kept: [Finding] = []
        for finding in run.findings {
            let used = (markers[finding.path] ?? []).filter { allows($0, finding) }
            run.usedMarkers.formUnion(used)
            if used.isEmpty { kept.append(finding) } else { run.suppressed.append(finding) }
        }
        run.findings = kept
    }

    private func allows(_ marker: Marker, _ finding: Finding) -> Bool {
        let isNear =
            [finding.line, finding.callLine].contains(marker.line) || (marker.alone && marker.line + 1 == finding.line)
        let inside = ["allow-state-read", "allow-shared-file", "allow-name", "allow-plain"]
        return isNear && (finding.rule.rawValue.hasPrefix("A") ? ["allow-anonymous"] : inside).contains(marker.kind)
    }
}
