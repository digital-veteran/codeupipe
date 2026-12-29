// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import java.util.concurrent.CompletableFuture
import java.util.concurrent.ExecutionException
import kotlin.coroutines.Continuation
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.resume
import kotlin.coroutines.startCoroutine
import kotlin.coroutines.suspendCoroutine

/** Runs a coroutine to its end. The runtime has no dependency on kotlinx.coroutines, and so the runner has none. */
fun <T> await(block: suspend () -> T): T {
    val done = CompletableFuture<T>()
    block.startCoroutine(
        Continuation(EmptyCoroutineContext) { result -> result.fold(done::complete, done::completeExceptionally) },
    )
    try {
        return done.get()
    } catch (error: ExecutionException) {
        throw error.cause!!
    }
}

/** Waits, and goes on in another thread. */
suspend fun yieldOnce() = suspendCoroutine { caller -> CompletableFuture.runAsync { caller.resume(Unit) } }
