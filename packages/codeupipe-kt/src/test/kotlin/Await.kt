// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ExecutionException
import java.util.concurrent.TimeUnit
import kotlin.coroutines.Continuation
import kotlin.coroutines.EmptyCoroutineContext
import kotlin.coroutines.resume
import kotlin.coroutines.startCoroutine
import kotlin.coroutines.suspendCoroutine

/** Runs a coroutine to its end, for a test. The package has no dependency on kotlinx.coroutines. */
fun <T> await(block: suspend () -> T): T {
    val done = CompletableFuture<T>()
    block.startCoroutine(
        Continuation(EmptyCoroutineContext) { result -> result.fold(done::complete, done::completeExceptionally) },
    )
    try {
        return done.get(20, TimeUnit.SECONDS)
    } catch (error: ExecutionException) {
        throw error.cause!!
    }
}

/** Waits, and goes on in another thread. */
suspend fun pause() = suspendCoroutine { caller ->
    CompletableFuture.runAsync({ caller.resume(Unit) }, CompletableFuture.delayedExecutor(1, TimeUnit.MILLISECONDS))
}
