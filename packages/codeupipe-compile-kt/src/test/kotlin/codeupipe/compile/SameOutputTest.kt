// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The compiled pipelines of src/test/expected give what the pipelines of src/test/fixtures give.
package codeupipe.compile

import codeupipe.Hook
import codeupipe.Payload
import codeupipe.Pipeline
import codeupipe.State
import kotlin.coroutines.Continuation
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.startCoroutine
import kotlin.test.Test
import kotlin.test.assertEquals

class SameOutputTest {
    private val lines = ArrayList<String>()

    // The steps of the fixtures do not leave the thread.
    private fun <T> wait(work: suspend () -> T): T {
        var result: Result<T>? = null
        work.startCoroutine(Continuation(EmptyCoroutineContext) { result = it })
        return result!!.getOrThrow()
    }

    private inner class EventHook : Hook {
        override fun before(step: String, payload: Payload) {
            lines.add("before $step")
        }

        override fun after(step: String, payload: Payload) {
            lines.add("after $step")
        }

        override fun onError(step: String, error: Exception, payload: Payload) {
            lines.add("error $step: ${error.message}")
        }
    }

    private fun state(executed: List<String>, skipped: List<String>, errors: List<Pair<String, Exception>>, timed: Collection<String>) {
        lines.add("executed $executed, skipped $skipped, timed $timed")
        errors.forEach { (label, error) -> lines.add("$label failed: ${error.message}") }
    }

    private fun taken(): List<String> = lines.toList().also { lines.clear() }

    // The order of the keys of a map is not a part of the result.
    private fun sorted(value: Any?): Any? = if (value is Map<*, *>) value.mapValues { sorted(it.value) }.toSortedMap(compareBy { it.toString() }) else value

    private fun result(work: () -> Map<String, Any?>): String =
        try {
            sorted(work()).toString()
        } catch (error: Exception) {
            "${error::class.simpleName}: ${error.message}"
        }

    private fun live(pipeline: Pipeline, input: Map<String, Any?>): List<String> {
        val state = State()
        pipeline.useHook(EventHook())
        pipeline.observe(true)
        val out = result { wait { pipeline.runAsync(Payload(input), state) }.toDict() }
        state(state.executed, state.skipped, state.errors.map { it.label to it.error }, state.timings.keys)
        lines.add(out)
        return taken()
    }

    // The present fields of a data class of a module, by the name of the key.
    private fun fields(data: Any, names: Map<String, String>): Map<String, Any?> = data::class.java.declaredFields
        .onEach { it.isAccessible = true }
        .filter { it.name != "cupOther" }
        .associate { (names[it.name] ?: it.name) to (it.get(data) to it.type) }
        .filterValues { (value, type) -> if (type == Any::class.java) value?.toString() != "Absent" else value != null }
        .mapValues { it.value.first }

    private val everything = mapOf("key_class" to "class", "class_" to "class", "other_tags" to "other tags")

    @Test
    fun pricing() {
        for ((price, qty) in listOf(100.0 to 12.0, 50.0 to 2.0, 9.99 to null)) {
            val data = compiled.pricing.PricingData(price = price, qty = qty)
            val events = object : compiled.pricing.Observer {
                override fun before(step: String, payload: compiled.pricing.PricingData) = add("before $step")
                override fun after(step: String, payload: compiled.pricing.PricingData) = add("after $step")
                override fun onError(step: String, error: Exception, payload: compiled.pricing.PricingData) = add("error $step: ${error.message}")
            }
            val state = compiled.pricing.State(timing = true)
            val out = result { fields(compiled.pricing.runObserved(data, state, listOf(events)), emptyMap()) }
            state(state.executed, state.skipped, state.errors.map { it.label to it.error }, state.timings.keys)
            lines.add(out)
            assertEquals(out, result { fields(compiled.pricing.run(data), emptyMap()) })
            assertEquals(compiled.pricing.PricingData(price = price, qty = qty), data)
            assertEquals(taken(), live(pricing.PricingPipeline(), fields(data, emptyMap())))
        }
    }

    private fun add(line: String) {
        lines.add(line)
    }

    @Test
    fun ledger() {
        for (total in listOf(4.0, 40.0, null)) {
            val data = compiled.ledger.LedgerData(total = total, owner = "Ada", cupOther = mapOf("other" to listOf(1, null)))
            val state = compiled.ledger.State(timing = true)
            val out = result { fields(compiled.ledger.runObserved(data, state), emptyMap()) + ("other" to listOf(1.0, null)) }
            state(state.executed, state.skipped, state.errors.map { it.label to it.error }, state.timings.keys)
            lines.add(out)
            assertEquals(out, result { fields(compiled.ledger.run(data), emptyMap()) + ("other" to listOf(1.0, null)) })
            assertEquals(taken(), live(ledger.LedgerPipeline(), fields(data, emptyMap()) + data.cupOther).filter(::isResult))
        }
    }

    // The lines that a run with no observer gives too.
    private fun isResult(line: String): Boolean = listOf("before ", "after ", "error ").none(line::startsWith)

    @Test
    fun everything() {
        val inputs = listOf(
            emptyMap(),
            mapOf("email" to "Ada@Example.com", "note" to null, "qty" to "3"),
            mapOf("email" to "A", "note" to mapOf("a" to true, "b" to 1), "qty" to 3, "total" to 2.5),
            mapOf("email" to ""),
            mapOf("tags" to "one"),
            mapOf("tags" to listOf("one", 2), "stop" to 1),
            mapOf("qty" to 2),
            mapOf("halt" to 1),
        )
        for (input in inputs) {
            val data = compiled.everything.EverythingData()
            if ("email" in input) data.email = input["email"] as String
            if ("total" in input) data.total = input["total"] as Double
            if ("note" in input) data.note = input["note"]
            if ("qty" in input) data.qty = input["qty"]
            if ("tags" in input) data.tags = input["tags"]
            if ("stop" in input) data.stop = input["stop"]
            if ("halt" in input) data.halt = input["halt"]
            val events = object : compiled.everything.Observer {
                override fun before(step: String, payload: compiled.everything.EverythingData) = add("before $step")
                override fun after(step: String, payload: compiled.everything.EverythingData) = add("after $step")
                override fun onError(step: String, error: Exception, payload: compiled.everything.EverythingData) =
                    add("error $step: ${error.message}")
            }
            val state = compiled.everything.State(timing = true)
            val out = result { fields(compiled.everything.runObserved(data, state, listOf(events)), everything) }
            state(state.executed, state.skipped, state.errors.map { it.label to it.error }, state.timings.keys)
            lines.add(out)
            assertEquals(out, result { fields(compiled.everything.run(data), everything) })
            assertEquals(taken().joinToString("\n"), live(shop.EverythingPipeline(), input).joinToString("\n"))
        }
    }

    @Test
    fun names() {
        val keys = mapOf("a_b" to "a\$b", "open_2" to "open", "lib_rate" to "lib rate", "other_mark" to "other mark")
        for (input in listOf(emptyMap(), mapOf("rate" to "low"))) {
            val data = compiled.names.NamesData()
            if ("rate" in input) data.rate = input["rate"] as String
            val state = compiled.names.State(timing = true)
            val out = result { fields(compiled.names.runObserved(data, state), keys) }
            state(state.executed, state.skipped, state.errors.map { it.label to it.error }, state.timings.keys)
            lines.add(out)
            assertEquals(out, result { fields(compiled.names.run(data), keys) })
            assertEquals(taken().joinToString("\n"), live(names.NamesPipeline(), input).filter(::isResult).joinToString("\n"))
        }
    }

    @Test
    fun signup() {
        for (input in listOf(mapOf("name" to "Ada"), mapOf("name" to "Bo", "vip" to 1, "count" to 4.0), emptyMap(), mapOf("name" to "C", "blocked" to true))) {
            val data = compiled.signup.SignupData(name = input["name"] as String?, count = input["count"] as Double?)
            if ("vip" in input) data.vip = input["vip"]
            if ("blocked" in input) data.blocked = input["blocked"]
            val events = object : compiled.signup.Observer {
                override suspend fun before(step: String, payload: compiled.signup.SignupData) = add("before $step")
                override suspend fun after(step: String, payload: compiled.signup.SignupData) = add("after $step")
                override suspend fun onError(step: String, error: Exception, payload: compiled.signup.SignupData) = add("error $step: ${error.message}")
            }
            val state = compiled.signup.State(timing = true)
            val out = result { fields(wait { compiled.signup.runObserved(data, state, listOf(events)) }, emptyMap()) }
            state(state.executed, state.skipped, state.errors.map { it.label to it.error }, state.timings.keys)
            lines.add(out)
            assertEquals(out, result { fields(wait { compiled.signup.runAsync(data) }, emptyMap()) })
            assertEquals(taken(), live(signup.SignupPipeline(), input))
        }
    }
}
