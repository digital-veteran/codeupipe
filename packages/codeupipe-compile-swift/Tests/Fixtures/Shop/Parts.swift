// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Foundation

let GREETING = "Welcome"

/// The keys that more than one step uses.
enum Keys {
    static let total = "total"
    static let tags = "tags"
}

let rounding = 100.0

/// A type of the files, with an extension.
struct Tier: Equatable {
    let name: String
}

extension Tier: CustomStringConvertible {
    public var description: String { name.uppercased() }
}

extension Double {
    /// With two digits after the point.
    func cents() -> Double { (self * rounding).rounded() / rounding }
}

struct ShopError: Error, CustomStringConvertible {
    let description: String
}
