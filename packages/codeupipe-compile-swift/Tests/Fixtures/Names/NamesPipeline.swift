// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Names that hide other names, and code that is easy to read in a wrong way.
import Codeupipe

let rate = 2
let note = "note"

/// The key "kept" is what the init gives, and not the constant.
struct KeepFilter: Filter {
    let key: String
    let mode: Mode

    init(_ note: String, mode: Mode = .off) {
        key = note
        self.mode = mode
    }

    func call(_ payload: inout Payload) {
        payload.insert(key, mode.rawValue)
        payload.insert(note, 7 / 2 /* a whole number */)
    }
}

/// These have the names of constants of the file, and other types.
struct HideFilter: Filter {
    func call(_ payload: inout Payload) {
        for (rate, _) in [("a", 1)] { payload.insert("loop", rate) }
        let found: String? = "b"
        if case .some(let rate) = found { payload.insert("case", rate) }
        ["c"].forEach { (rate: String) in payload.insert("closure", rate) }
        let (_, second) = (1, "d")
        payload.insert("tuple", second)
        func rate(_ text: String) -> String { text }
        payload.insert("function", rate("e"))
    }
}

struct ScopeFilter: Filter {
    func call(_ payload: inout Payload) {
        do {
            let rate = "inside"
            payload.insert("inside", rate)
        }
        payload.insert("outside", rate)
    }
}

/// "shop.total" is a member of a value, also when a directory has the name "shop".
struct NamesOfDirectories: Sendable {
    let total = 5
}

struct FilesFilter: Filter {
    func call(_ payload: inout Payload) {
        let names = NamesOfDirectories()
        payload.insert("total", names.total)
        payload.insert("max", max(1, 2))
        payload.insert("shown", shown(first + second))
        #if CUP_NEVER
            payload.insert("never", 1)
        #endif
    }
}

let total = "not this one"

public final class NamesPipeline: Pipeline, @unchecked Sendable {
    public override init() {
        super.init()
        addFilter(KeepFilter("kept", mode: .half))
        addFilter(HideFilter())
        addFilter(ScopeFilter())
        addFilter(FilesFilter())
    }
}
