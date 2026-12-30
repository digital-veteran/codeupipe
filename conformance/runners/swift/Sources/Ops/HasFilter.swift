import Codeupipe

struct HasFilter: Filter {
    let key: String
    let to: String

    func call(_ payload: inout Payload) {
        payload.insert(to, payload.has(key))
    }
}
