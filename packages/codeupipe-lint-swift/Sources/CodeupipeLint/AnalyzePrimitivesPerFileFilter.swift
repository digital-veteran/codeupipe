// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Finds each primitive after the first in a file: CUP-I005. A file of tests is not checked.
///
/// Reads sources. Writes findings.
struct AnalyzePrimitivesPerFileFilter: FilterOf {
    func call(_ run: inout LintRun) {
        for source in run.sources where !source.isTest {
            guard let first = source.primitives.first else { continue }
            for other in source.primitives.dropFirst() {
                let what = "\(other.role) `\(other.type.name)` shares this file with \(first.role) `\(first.type.name)`"
                run.findings.append(Rule.I005.finding(source.code, other.type.nameAt, what))
            }
        }
    }
}
