// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation

/// Refuses, with exit code 1, when one of the files exists: a file is never overwritten.
///
/// Reads root and components.
struct RefuseExistingFilter: FilterOf {
    func call(_ run: inout AddRun) throws {
        let all = run.components.flatMap { [$0.componentPath, $0.testPath] }
        let found = all.filter { FileManager.default.fileExists(atPath: run.path($0)) }
        if !found.isEmpty { throw Refusal(found.map { "\($0) exists" }.joined(separator: "\n"), exitCode: 1) }
    }
}
