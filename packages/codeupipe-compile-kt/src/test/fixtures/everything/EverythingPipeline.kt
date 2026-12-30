// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Each shape that the compiler takes.
package shop

import codeupipe.*
import shop.parts.TOTAL
import shop.parts.Tier
import shop.parts.cents
import java.util.Locale as Region

class CleanFilter : Filter {
    override fun call(payload: Payload) {
        val email = (payload.get("email") as String).lowercase(Region.ROOT)
        check(email.isNotEmpty()) { "no email" }
        payload.insert("email", email)
    }
}

internal class GreetFilter : Filter {
    override fun call(payload: Payload) {
        val email = payload.get("email") as? String ?: "nobody"
        payload.insert(
            "greeting",
            shop.parts.GREETING + ", $email" +
                " (${Tier("gold").upper()})",
        )
        payload.insert("length", shop.parts.GREETING.length)
    }
}

/** A step that is used two times, with another key. */
class AppendFilter(private val key: String, private val value: Any?) : Filter {
    override fun call(payload: Payload) {
        val list = ArrayList<Any?>()
        if (payload.has(key) && payload.get(key) != null) {
            val old = payload.get(key) as? List<*> ?: throw IllegalStateException("'$key' is not a list")
            list.addAll(old)
        }
        list.add(value)
        payload.insert(key, list)
    }
}

class CopyFilter(from: String) : Filter {
    private val source = from
    private val target: String = "kept"

    override fun call(payload: Payload) {
        payload.insert(target, payload.get(source))
        if (payload.has(source)) payload.remove(source)
    }
}

class TotalFilter(private val rates: List<Double>, private val count: Int = 1) : Filter {
    override fun call(payload: Payload) {
        var total = payload.get(TOTAL) as Double? ?: 0.0
        for (rate in rates) total += rate * count
        payload.insert(TOTAL, total.cents())
        payload.insert("large", isLarge(payload))
    }

    private fun isLarge(given: Payload): Boolean = given.get("total", 0.0) as Double > LIMIT

    private companion object {
        const val LIMIT = 3
    }
}

object RatioFilter : Filter {
    override fun call(payload: Payload) {
        val over = -(payload.get("total") as Double)
        payload.insert("ratio", if (over < 0) 1 / over else 0.0)
        payload.insert("class", if (payload.get("large") as? Boolean ?: false) "big" else "small")
        payload.insert("seen", payload.get("qty", "none"))
        payload.insert("sizes", mapOf<String, Any?>("a" to listOf(1, 2.5), "b" to null))
    }
}

class HasEmailPredicate : Predicate {
    override fun test(payload: Payload): Boolean {
        return payload.has("email")
    }
}

class CountTap : Tap {
    override fun observe(payload: Payload) {
        if (payload.get("total") == null) throw IllegalStateException("no total")
    }
}

class InnerPipeline : Pipeline() {
    init {
        val rates = listOf(0.5, 1.25)
        addTap(CountTap())
        addFilter(TotalFilter(rates, count = 2))
        addFilter(TotalFilter(listOf(1.0)))
        addFilter(RatioFilter)
    }
}

class TraceHook(private val name: String) : Hook {
    override fun before(step: String, payload: Payload) {
        if (step == name && payload.has("stop")) throw IllegalStateException("stopped at $name")
    }

    override fun after(step: String, payload: Payload) {
        if (step == name && payload.has("halt")) throw IllegalStateException("halted after $name")
    }
}

class EverythingPipeline : Pipeline() {
    init {
        observe(timing = false)
        useHook(TraceHook("InnerPipeline"))
        val clean = CleanFilter()
        addValve(HasEmailPredicate(), clean)
        this.addValve(HasEmailPredicate(), GreetFilter())
        addFilter(AppendFilter("tags", "new"))
        addFilter(shop.AppendFilter("tags", 7))
        addFilter(AppendFilter("other tags", listOf(1, TOTAL)))
        addValve(KeyPredicate("note"), CopyFilter("note"))
        addValve(KeyPredicate("qty", KeyType.NUMBER), CleanFilter())
        addPipeline(InnerPipeline())
        addTap(CountTap())
    }
}
