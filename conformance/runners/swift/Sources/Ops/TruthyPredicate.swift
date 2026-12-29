// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct TruthyPredicate: Predicate {
    let key: String

    func test(_ payload: Payload) -> Bool {
        switch payload.get(key) {
        case nil, .null?: false
        case .bool(let value)?: value
        case .number(let value)?: value != 0
        case .string(let value)?: !value.isEmpty
        case .list(let value)?: !value.isEmpty
        case .map(let value)?: !value.isEmpty
        }
    }
}
