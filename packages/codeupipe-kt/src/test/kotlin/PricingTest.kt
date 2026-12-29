// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.Payload
import pricing.PricingPipeline
import pricingasync.PricingAsyncPipeline
import kotlin.test.Test
import kotlin.test.assertEquals

class PricingTest {
    @Test
    fun `the example prices an order`() {
        val out = PricingPipeline().run(Payload("price" to 100, "qty" to 12))
        assertEquals(mapOf("price" to 90.0, "qty" to 12.0, "bulk" to true), out.toDict())
    }

    @Test
    fun `the async example asks for the rate`() {
        val out = await { PricingAsyncPipeline().runAsync(Payload("price" to 100, "tier" to "gold")) }
        assertEquals(80.0, out.get("price"))
    }
}
