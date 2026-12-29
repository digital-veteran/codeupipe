// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// The error of a step of a case.
struct OpError: Error, CustomStringConvertible {
    let description: String
}
