import Codeupipe

/// The error of a step of a case.
struct OpError: Error, CustomStringConvertible {
    let description: String
}
