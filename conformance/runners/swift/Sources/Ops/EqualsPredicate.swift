// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct EqualsPredicate: Predicate {
    let key: String
    let value: Value

    func test(_ payload: Payload) -> Bool {
        payload.get(key, .null) == value
    }
}
