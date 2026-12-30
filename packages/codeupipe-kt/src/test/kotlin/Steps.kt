// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.AsyncFilter
import codeupipe.AsyncHook
import codeupipe.AsyncTap
import codeupipe.Filter
import codeupipe.Hook
import codeupipe.Payload
import codeupipe.Predicate
import codeupipe.Tap

class SetFilter(private val key: String, private val value: Any?) : Filter {
    override fun call(payload: Payload) {
        payload.insert(key, value)
    }
}

class FailFilter(private val error: Throwable = IllegalStateException("boom")) : Filter {
    override fun call(payload: Payload): Unit = throw error
}

class WaitFilter(private val key: String) : AsyncFilter {
    override suspend fun call(payload: Payload) {
        pause()
        payload.insert(key, true)
    }
}

class HasPredicate(private val key: String) : Predicate {
    override fun test(payload: Payload): Boolean = payload.has(key)
}

class SeeTap(private val seen: MutableList<Any?>, private val key: String) : Tap {
    override fun observe(payload: Payload) {
        seen.add(payload.get(key))
    }
}

class FailTap(private val error: Throwable = IllegalStateException("sink down")) : Tap {
    override fun observe(payload: Payload): Unit = throw error
}

class WaitTap(private val error: Exception?) : AsyncTap {
    override suspend fun observe(payload: Payload) {
        pause()
        if (error != null) throw error
    }
}

class EventHook(private val events: MutableList<String>) : Hook {
    override fun before(step: String, payload: Payload) {
        events.add("before:$step")
    }

    override fun after(step: String, payload: Payload) {
        events.add("after:$step")
    }

    override fun onError(step: String, error: Exception, payload: Payload) {
        events.add("error:$step:${error.message}")
    }
}

class WaitHook(private val events: MutableList<String>) : AsyncHook {
    override suspend fun before(step: String, payload: Payload) {
        pause()
        events.add("before:$step")
    }

    override suspend fun onError(step: String, error: Exception, payload: Payload) {
        pause()
        events.add("error:$step")
    }
}

/** Fails at one event of one step. */
class FailHook(private val event: String, private val at: String) : Hook {
    override fun before(step: String, payload: Payload) {
        if (event == "before" && step == at) error("hook down")
    }

    override fun after(step: String, payload: Payload) {
        if (event == "after" && step == at) error("hook down")
    }
}
