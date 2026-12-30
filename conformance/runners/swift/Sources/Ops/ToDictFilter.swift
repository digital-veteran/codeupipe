import Codeupipe

struct ToDictFilter: Filter {
    let to: String

    func call(_ payload: inout Payload) {
        payload.insert(to, payload.toDict())
    }
}
