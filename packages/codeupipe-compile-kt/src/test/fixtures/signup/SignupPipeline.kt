// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Steps that wait, and steps that do not, in one pipeline.
package signup

import codeupipe.AsyncFilter
import codeupipe.AsyncHook
import codeupipe.AsyncTap
import codeupipe.Filter
import codeupipe.Hook
import codeupipe.KeyPredicate
import codeupipe.Payload
import codeupipe.Pipeline
import kotlin.coroutines.resume
import kotlin.coroutines.suspendCoroutine

/** Gives the value after the coroutine stopped one time. */
suspend fun <T> later(value: T): T = suspendCoroutine { it.resume(value) }

class LookUpFilter(private val plan: String) : AsyncFilter {
    override suspend fun call(payload: Payload) {
        val name = payload.get("name") as String
        payload.insert("plan", later(plan) + " for " + name)
    }
}

class CountFilter : Filter {
    override fun call(payload: Payload) {
        payload.insert("count", (payload.get("count") as? Double ?: 0.0) + 1)
    }
}

class SendTap : AsyncTap {
    override suspend fun observe(payload: Payload) {
        throw IllegalStateException("not sent to " + later(payload.get("name") as? String))
    }
}

class DetailsPipeline : Pipeline() {
    init {
        addFilter(CountFilter())
        addFilter(LookUpFilter("basic"))
    }
}

class GuardHook : AsyncHook {
    override suspend fun before(step: String, payload: Payload) {
        if (later(step) == "" && payload.has("blocked")) throw IllegalStateException("blocked")
    }
}

class QuietHook : Hook {
    override fun after(step: String, payload: Payload) {
        check(step != "never")
    }
}

class SignupPipeline : Pipeline() {
    init {
        useHook(GuardHook())
        useHook(QuietHook())
        addFilter(CountFilter())
        addTap(SendTap())
        addValve(KeyPredicate("vip"), LookUpFilter("gold"))
        addPipeline(DetailsPipeline())
    }
}
