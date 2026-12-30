import Codeupipe

struct SetFilter: Filter {
    let key: String
    let value: Value

    func call(_ payload: inout Payload) {
        payload.insert(key, value)
    }
}
