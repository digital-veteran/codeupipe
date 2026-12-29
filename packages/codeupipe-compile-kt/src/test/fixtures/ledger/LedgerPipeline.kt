// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Uses the Payload as a whole: toDict, copy and merge.
package ledger

import codeupipe.Filter
import codeupipe.Payload
import codeupipe.Pipeline
import codeupipe.Tap

/** Tries a change on a copy, keeps the copy as a map, and takes it for large totals. */
class DraftFilter : Filter {
    override fun call(payload: Payload) {
        val draft = payload.copy()
        val total = draft.get("total") as Double
        draft.insert("total", total * 2)
        draft.insert("owner", "draft")
        payload.insert("draft", draft.toDict())
        if (total > 10) payload.merge(draft)
    }
}

class StampFilter : Filter {
    override fun call(payload: Payload) {
        val owner = payload.get("owner") as? String ?: ""
        payload.merge(Payload("stamp" to "$owner!", "count" to 1, "empty" to null, "owner" to payload.get("draft")))
        payload.merge(Payload(mapOf("stamp" to "-" + payload.get("stamp") as String)))
        payload.merge(Payload())
    }
}

/** Writes text over a key that holds a number. */
class LabelFilter : Filter {
    override fun call(payload: Payload) {
        payload.insert("count", "one")
    }
}

/** Fails with the data in its message, so that a test can see it. */
class ReportTap : Tap {
    override fun observe(payload: Payload) {
        val seen: Payload = payload.copy()
        seen.remove("draft")
        seen.remove("owner")
        throw IllegalStateException(seen.toDict().toSortedMap().toString())
    }
}

class LedgerPipeline : Pipeline() {
    init {
        addFilter(DraftFilter())
        addFilter(StampFilter())
        addFilter(LabelFilter())
        addTap(ReportTap())
    }
}
