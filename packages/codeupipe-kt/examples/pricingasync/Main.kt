// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricingasync

import codeupipe.Payload

/** A pipeline with an async step runs with runAsync, in a coroutine. */
suspend fun main() {
    val result = PricingAsyncPipeline().runAsync(Payload("price" to 100, "qty" to 12, "tier" to "gold"))
    println("result:   ${result.toDict().toSortedMap()}")
}
