// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// A case that this runner cannot express. It is reported, never judged.
struct Unsupported: Error {
    let reason: String
}

/// A part of a case: an object of its JSON.
struct Spec {
    let fields: [String: Value]

    // cup: allow-plain reads the fields of a case
    func value(_ name: String) throws -> Value {
        guard let value = fields[name] else { throw Unsupported(reason: "the step has no '\(name)'") }
        return value
    }

    // cup: allow-plain reads the fields of a case
    func text(_ name: String) throws -> String {
        guard let text = try value(name).string else { throw Unsupported(reason: "'\(name)' is not text") }
        return text
    }

    func isTrue(_ name: String) -> Bool { fields[name] == true }

    func spec(_ name: String) throws -> Spec { Spec(fields: try value(name).map ?? [:]) }

    func specs(_ name: String) throws -> [Spec] { (try value(name).list ?? []).map { Spec(fields: $0.map ?? [:]) } }

    func payload(_ name: String) throws -> Payload { Payload(try value(name).map ?? [:]) }
}
