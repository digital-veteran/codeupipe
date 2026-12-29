// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.FilterOf
import codeupipe.PipelineData
import codeupipe.PipelineOf
import codeupipe.PredicateOf
import kotlin.test.Test
import kotlin.test.assertEquals

data class Order(var price: Double, var qty: Double, var bulk: Boolean = false) : PipelineData<Order> {
    override fun copy(): Order = Order(price, qty, bulk)
}

class BulkPredicate : PredicateOf<Order> {
    override fun test(payload: Order): Boolean = payload.qty >= 10
}

class MarkFilter : FilterOf<Order> {
    override fun call(payload: Order) {
        payload.bulk = true
    }
}

class TypedPipelineTest {
    @Test
    fun `a pipeline carries a type of its own`() {
        val pipeline = PipelineOf<Order>()
        pipeline.addValve(BulkPredicate(), MarkFilter())
        pipeline.observe(lineage = true)
        val input = Order(100.0, 12.0)
        assertEquals(Order(100.0, 12.0, true), pipeline.run(input))
        assertEquals(Order(100.0, 12.0), input)
        pipeline.run(Order(1.0, 1.0))
        assertEquals(listOf("MarkFilter"), pipeline.state.skipped)
    }
}
