// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.Filter
import codeupipe.Payload
import codeupipe.Pipeline
import codeupipe.PipelineOf
import codeupipe.State
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertIs
import kotlin.test.assertSame
import kotlin.test.assertTrue

class InnerPipeline : Pipeline() {
    init {
        addFilter(SetFilter("inner", 1))
        addTap(FailTap())
    }
}

class PipelineTest {
    @Test
    fun `steps run in order on a copy, and State has what ran`() {
        val seen = mutableListOf<Any?>()
        val pipeline = Pipeline()
        pipeline.addFilter(SetFilter("a", 1))
        pipeline.addValve(HasPredicate("a"), SetFilter("b", 2))
        pipeline.addValve(HasPredicate("no"), FailFilter())
        pipeline.addTap(SeeTap(seen, "b"))
        pipeline.addTap(FailTap())
        pipeline.addPipeline(InnerPipeline())
        val input = Payload()
        val out = pipeline.run(input)
        assertEquals(mapOf<String, Any?>("a" to 1.0, "b" to 2.0, "inner" to 1.0), out.toDict())
        assertEquals(emptyMap(), input.toDict())
        assertEquals(listOf<Any?>(2.0), seen)
        assertEquals(
            listOf("SetFilter", "SetFilter#2", "FailFilter", "SeeTap", "FailTap", "InnerPipeline"),
            pipeline.labels,
        )
        assertEquals(pipeline.labels - "FailFilter", pipeline.state.executed)
        assertEquals(listOf("FailFilter"), pipeline.state.skipped)
        assertEquals(listOf("FailTap"), pipeline.state.errors.map { it.label })
        assertEquals("sink down", pipeline.state.errors[0].error.message)
        assertTrue(pipeline.state.timings.isEmpty())
    }

    @Test
    fun `a failure of a Filter stops the run, and Hooks see it for the step and then for the pipeline`() {
        val events = mutableListOf<String>()
        val error = IllegalStateException("boom")
        val pipeline = Pipeline()
        pipeline.useHook(EventHook(events))
        pipeline.addFilter(SetFilter("a", 1))
        pipeline.addTap(FailTap())
        pipeline.addFilter(FailFilter(error))
        pipeline.addFilter(SetFilter("b", 1))
        assertSame(error, assertFailsWith<IllegalStateException> { pipeline.run(Payload()) })
        assertEquals(
            listOf("before:", "before:SetFilter", "after:SetFilter", "before:FailFilter", "error:FailFilter:boom", "error::boom"),
            events,
        )
        assertEquals(listOf("SetFilter", "FailTap"), pipeline.state.executed)
    }

    @Test
    fun `a Hook that fails before or after a step fails the step, and the Hooks see it`() {
        for ((event, executed) in mapOf("before" to emptyList(), "after" to listOf("SetFilter"))) {
            val events = mutableListOf<String>()
            val pipeline = Pipeline()
            pipeline.useHook(EventHook(events))
            pipeline.useHook(FailHook(event, "SetFilter"))
            pipeline.addFilter(SetFilter("a", 1))
            pipeline.observe(timing = true)
            for (run in listOf<() -> Payload>({ pipeline.run(Payload()) }, { await { pipeline.runAsync(Payload()) } })) {
                events.clear()
                assertEquals("hook down", assertFailsWith<IllegalStateException> { run() }.message)
                assertEquals(listOf("error:SetFilter:hook down", "error::hook down"), events.takeLast(2), event)
                assertEquals(executed, pipeline.state.executed)
                assertEquals(setOf("SetFilter"), pipeline.state.timings.keys)
            }
        }
    }

    @Test
    fun `a failure of a Predicate stops the run`() {
        val pipeline = Pipeline()
        pipeline.addValve(
            object : codeupipe.Predicate {
                override fun test(payload: Payload): Boolean = error("no answer")
            },
            SetFilter("a", 1),
        )
        assertEquals("no answer", assertFailsWith<IllegalStateException> { pipeline.run(Payload()) }.message)
    }

    @Test
    fun `an Error is not a failure of a step`() {
        val events = mutableListOf<String>()
        val pipeline = Pipeline()
        pipeline.useHook(EventHook(events))
        pipeline.addTap(FailTap(StackOverflowError()))
        assertFailsWith<StackOverflowError> { pipeline.run(Payload()) }
        assertEquals(listOf("before:"), events)
    }

    @Test
    fun `a nested pipeline that fails leaves the data as it was`() {
        val inner = Pipeline()
        inner.addFilter(SetFilter("a", 1))
        inner.addFilter(FailFilter())
        val outer = Pipeline()
        outer.addPipeline(inner)
        var left: Map<String, Any?>? = null
        outer.useHook(object : codeupipe.Hook {
            override fun onError(step: String, error: Exception, payload: Payload) {
                left = payload.toDict()
            }
        })
        assertFailsWith<IllegalStateException> { outer.run(Payload()) }
        assertEquals(emptyMap(), left)
        assertEquals(listOf("Pipeline"), outer.labels)
        assertEquals(listOf("SetFilter"), inner.state.executed)
    }

    @Test
    fun `timing and lineage are off until observe turns them on`() {
        val pipeline = Pipeline()
        pipeline.addFilter(SetFilter("a", 1))
        pipeline.addValve(HasPredicate("no"), FailFilter())
        pipeline.addTap(FailTap())
        assertTrue(pipeline.run(Payload()).lineage.isEmpty())
        pipeline.observe(timing = true, lineage = true)
        assertEquals(listOf("SetFilter", "FailFilter"), pipeline.run(Payload()).lineage)
        assertEquals(listOf("SetFilter", "FailFilter"), pipeline.state.timings.keys.toList())
    }

    @Test
    fun `a step with no class name is anonymous`() {
        val pipeline = Pipeline()
        class LocalFilter : Filter {
            override fun call(payload: Payload) = Unit
        }
        pipeline.addFilter(object : Filter {
            override fun call(payload: Payload) = Unit
        })
        pipeline.addFilter(LocalFilter())
        assertEquals(listOf("anonymous", "LocalFilter"), pipeline.labels)
    }

    @Test
    fun `the state is that of the run that started last, once it has ended`() {
        val pipeline = Pipeline()
        var again = true
        pipeline.addFilter(object : Filter {
            override fun call(payload: Payload) {
                if (again) {
                    again = false
                    pipeline.run(Payload("inner" to true))
                }
            }
        })
        pipeline.addValve(HasPredicate("inner"), SetFilter("a", 1))
        val own = State()
        pipeline.run(Payload(), own)
        assertEquals(listOf("SetFilter"), own.skipped)
        assertEquals(emptyList(), pipeline.state.skipped)
    }

    @Test
    fun `one pipeline runs in many threads`() {
        val pipeline = Pipeline()
        pipeline.addValve(HasPredicate("a"), SetFilter("b", 1))
        pipeline.addPipeline(InnerPipeline())
        val pool = Executors.newFixedThreadPool(8)
        val ready = CountDownLatch(8)
        val runs = List(8) { thread ->
            pool.submit {
                ready.countDown()
                ready.await()
                repeat(500) {
                    val state = State()
                    val out = pipeline.run(if (thread % 2 == 0) Payload("a" to thread) else Payload(), state)
                    check(out.has("b") == (thread % 2 == 0) && out.has("inner"))
                    check(state.executed.size + state.skipped.size == 2)
                }
            }
        }
        runs.forEach { it.get(20, TimeUnit.SECONDS) }
        pool.shutdown()
        assertEquals(2, pipeline.state.executed.size + pipeline.state.skipped.size)
    }

    @Test
    fun `Pipeline is PipelineOf a Payload`() {
        assertIs<PipelineOf<Payload>>(Pipeline())
    }
}
