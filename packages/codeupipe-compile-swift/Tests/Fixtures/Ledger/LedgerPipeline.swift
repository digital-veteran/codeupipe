// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Tries a change on a copy, keeps the copy as a map, and takes it for large totals.
struct DraftFilter: Filter {
    func call(_ payload: inout Payload) throws {
        var draft = payload.copy()
        guard let total = draft.get("total")?.number else { throw LedgerError(text: "no total") }
        draft.insert("total", total * 2)
        draft.insert("owner", "draft")
        payload.insert("draft", draft.toDict())
        if total > 10 { payload.merge(draft) }
        if total > 100 {
            draft.insert("owner", "large")
            payload = draft
        }
    }
}

struct LedgerError: Error, CustomStringConvertible {
    let text: String
    var description: String { text }
}

struct StampFilter: Filter {
    func call(_ payload: inout Payload) {
        let owner = payload.get("owner")?.string ?? ""
        payload.merge([
            "stamp": "\(owner)!", "count": 1, "empty": nil,
            "owner": payload.get("draft", nil),
        ])
        payload.merge(Payload(["stamp": Value("-" + payload.get("stamp")!.string!)]))
        payload.merge([:])
    }
}

/// Writes text over a key that holds a number.
struct LabelFilter: Filter {
    func call(_ payload: inout Payload) {
        payload.insert("count", "one")
    }
}

/// Fails with the data in its message, so that a test can see it.
struct ReportTap: Tap {
    func observe(_ payload: Payload) throws {
        var seen: Payload = payload
        seen.remove("draft")
        seen.remove("owner")
        throw LedgerError(text: "\(Value(seen.toDict()))")
    }
}

public final class LedgerPipeline: Pipeline, @unchecked Sendable {
    public override init() {
        super.init()
        addFilter(DraftFilter())
        addFilter(StampFilter())
        addFilter(LabelFilter())
        addTap(ReportTap())
    }
}
