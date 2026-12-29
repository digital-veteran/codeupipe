// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Gives the findings as sorted report lines, and the exit code.
///
/// A warning is in the report and is counted apart. It does not make the exit code 1, unless the run is strict.
///
/// Reads findings, suppressed, errors and strict. Writes findings (sorted), report, errorReport and exitCode.
struct FormatReportFilter: FilterOf {
    func call(_ run: inout LintRun) {
        run.findings.sort { ($0.path, $0.line, $0.col, $0.rule.id) < ($1.path, $1.line, $1.col, $1.rule.id) }
        let warnings = run.findings.filter(\.rule.isWarning).count
        let real = run.findings.count - warnings
        run.report = run.findings.map { $0.text + "\n" }.joined()
        run.report += real == 0 ? "No findings" : counted(real, "finding")
        run.report += run.suppressed.isEmpty ? "." : " (\(run.suppressed.count) suppressed)."
        run.report += warnings == 0 ? "" : " \(counted(warnings, "warning"))."
        run.errorReport = run.errors.map { "error: \($0)\n" }.joined()
        run.exitCode = !run.errors.isEmpty ? 2 : real > 0 || (warnings > 0 && run.strict) ? 1 : 0
    }

    private func counted(_ count: Int, _ noun: String) -> String { "\(count) \(noun)\(count == 1 ? "" : "s")" }
}
