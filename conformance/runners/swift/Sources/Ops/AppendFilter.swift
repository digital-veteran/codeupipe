import Codeupipe

struct AppendFilter: Filter {
    let key: String
    let value: Value

    func call(_ payload: inout Payload) {
        payload.insert(key, (payload.get(key)?.list ?? []) + [value])
    }
}
