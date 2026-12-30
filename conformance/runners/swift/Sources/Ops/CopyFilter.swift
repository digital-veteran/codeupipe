import Codeupipe

struct CopyFilter: Filter {
    let from: String
    let to: String

    func call(_ payload: inout Payload) {
        payload.insert(to, payload.get(from))
    }
}
