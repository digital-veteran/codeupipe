import Codeupipe

struct MergeFilter: Filter {
    let other: Payload

    func call(_ payload: inout Payload) {
        payload.merge(other)
    }
}
