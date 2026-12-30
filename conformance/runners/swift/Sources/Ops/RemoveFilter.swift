import Codeupipe

struct RemoveFilter: Filter {
    let key: String

    func call(_ payload: inout Payload) {
        payload.remove(key)
    }
}
