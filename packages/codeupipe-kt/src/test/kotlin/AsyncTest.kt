// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.AsyncStepInSyncRun
import codeupipe.Payload
import codeupipe.Pipeline
import codeupipe.State
import kotlin.coroutines.cancellation.CancellationException
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class AsyncTest {
    private fun mixed(): Pipeline {
        val inner = Pipeline()
        inner.addFilter(WaitFilter("inner"))
        val pipeline = Pipeline()
        pipeline.addFilter(SetFilter("a", 1))
        pipeline.addFilter(WaitFilter("b"))
        pipeline.addValve(HasPredicate("b"), WaitFilter("c"))
        pipeline.addTap(WaitTap(IllegalStateException("sink down")))
        pipeline.addTap(FailTap())
        pipeline.addPipeline(inner)
        return pipeline
    }

    @Test
    fun `runAsync runs both kinds of step, in order`() {
        val pipeline = mixed()
        val out = await { pipeline.runAsync(Payload()) }
        assertEquals(mapOf("a" to 1.0, "b" to true, "c" to true, "inner" to true), out.toDict())
        assertEquals(pipeline.labels, pipeline.state.executed)
        assertEquals(listOf("WaitTap", "FailTap"), pipeline.state.errors.map { it.label })
    }

    @Test
    fun `run refuses an async step or Hook before a step runs`() {
        val state = State()
        val refused = assertFailsWith<AsyncStepInSyncRun> { mixed().run(Payload(), state) }
        assertEquals("run cannot run async step 'WaitFilter'. Use runAsync", refused.message)
        assertEquals(emptyList(), state.executed)

        val outer = Pipeline()
        outer.addFilter(SetFilter("a", 1))
        outer.addPipeline(mixed())
        assertFailsWith<AsyncStepInSyncRun> { outer.run(Payload(), state) }

        val hooked = Pipeline()
        hooked.useHook(WaitHook(mutableListOf()))
        assertFailsWith<AsyncStepInSyncRun> { hooked.run(Payload(), state) }
        assertEquals(emptyList(), state.executed)
    }

    @Test
    fun `Hooks of both kinds see a failing step`() {
        val events = mutableListOf<String>()
        val pipeline = Pipeline()
        pipeline.useHook(WaitHook(events))
        pipeline.useHook(EventHook(events))
        pipeline.addFilter(WaitFilter("a"))
        pipeline.addFilter(FailFilter())
        assertFailsWith<IllegalStateException> { await { pipeline.runAsync(Payload()) } }
        assertEquals(
            listOf(
                "before:", "before:", "before:WaitFilter", "before:WaitFilter", "after:WaitFilter", "before:FailFilter",
                "before:FailFilter", "error:FailFilter", "error:FailFilter:boom", "error:", "error::boom",
            ),
            events,
        )
    }

    @Test
    fun `a cancelled run ends, and is not a failure of a step`() {
        val events = mutableListOf<String>()
        val pipeline = Pipeline()
        pipeline.useHook(EventHook(events))
        pipeline.addTap(WaitTap(CancellationException("cancelled")))
        pipeline.addFilter(SetFilter("a", 1))
        assertFailsWith<CancellationException> { await { pipeline.runAsync(Payload()) } }
        assertEquals(listOf("before:"), events)
        assertEquals(emptyList(), pipeline.state.errors)
    }
}
