// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe
import Foundation

/// Finds a primitive whose type name or file name does not fit: CUP-I006, I007. A file of tests is not checked.
///
/// CUP-I007: the type name ends with its role, such as Filter. CUP-I006: the file name is the type name, then ".swift".
///
/// Reads sources. Writes findings.
struct AnalyzePrimitiveNamesFilter: FilterOf {
    func call(_ run: inout LintRun) {
        for source in run.sources where !source.isTest {
            let file = (source.code.path as NSString).lastPathComponent
            for primitive in source.primitives {
                let name = primitive.type.name
                let wanted = name.hasSuffix(primitive.role) ? name : name + primitive.role
                if wanted != name {
                    let what = "\(primitive.role) `\(name)` does not say what it is. Name it `\(wanted)`"
                    run.findings.append(Rule.I007.finding(source.code, primitive.type.nameAt, what))
                }
                if file != wanted + ".swift" {
                    let what = "`\(wanted)` is in `\(file)`. Put it in `\(wanted).swift`"
                    run.findings.append(Rule.I006.finding(source.code, primitive.type.nameAt, what))
                }
            }
        }
    }
}
