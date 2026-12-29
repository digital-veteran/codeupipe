// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

struct MergeFilter: Filter {
    let other: Payload

    func call(_ payload: inout Payload) {
        payload.merge(other)
    }
}
