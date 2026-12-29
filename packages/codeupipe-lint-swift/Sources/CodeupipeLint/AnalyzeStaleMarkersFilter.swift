// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Finds a "cup: allow-..." comment that allowed no finding: CUP-I009, a warning.
///
/// A comment stays when the code that it was for is gone or has moved, or when its kind has a spelling error.
///
/// Reads sources and usedMarkers (from ApplySuppressionsFilter). Writes findings.
struct AnalyzeStaleMarkersFilter: FilterOf {
    func call(_ run: inout LintRun) {
        for marker in run.sources.flatMap(\.markers) where !run.usedMarkers.contains(marker) {
            let what = "The comment `cup: \(marker.kind)` allows nothing"
            run.findings.append(Rule.I009.finding(marker.path, marker.line, marker.col, what))
        }
    }
}
