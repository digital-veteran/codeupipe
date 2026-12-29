// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Drops the findings of the rules that are switched off (cup.config.json and --disable).
///
/// Reads disable and findings. Writes findings.
struct DropDisabledFilter: FilterOf {
    func call(_ run: inout LintRun) {
        let disable = run.disable
        run.findings.removeAll { disable.contains($0.rule.id) }
    }
}
