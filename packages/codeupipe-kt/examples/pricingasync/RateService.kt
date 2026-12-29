// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricingasync

import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import kotlin.coroutines.resume
import kotlin.coroutines.suspendCoroutine

/** In the place of a service on the network: it answers after a short time, on another thread. */
object RateService {
    // cup: allow-plain in the place of a service on the network
    suspend fun rateFor(tier: String): Double {
        val rate = if (tier == "gold") 0.2 else 0.1
        return suspendCoroutine { caller ->
            val later = CompletableFuture.delayedExecutor(5, TimeUnit.MILLISECONDS)
            CompletableFuture.runAsync({ caller.resume(rate) }, later)
        }
    }
}
