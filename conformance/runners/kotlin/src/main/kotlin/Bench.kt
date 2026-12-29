// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import codeupipe.Payload
import codeupipe.Pipeline

/**
 * Times the scenarios as the Python, Rust and Go runners do, so that conformance/bench.py can put the numbers side by
 * side.
 */
object Bench {
    private const val RUNS = 20_000
    private const val REPEATS = 5

    // A JVM compiles code while it runs: the first runs are not timed.
    private const val WARM_UP = 5

    // Keeps a result, so that the JVM cannot drop the work.
    @Volatile
    private var kept = 0

    private fun write(data: HashMap<String, Double>, key: String) {
        data[key] = (data[key] ?: 0.0) + 1
    }

    /** The reference workload: ten map writes behind ten function calls, with no framework. */
    // cup: allow-plain the reference has no framework
    private fun reference() {
        val data = hashMapOf("a" to 1.0)
        for (key in KEYS) write(data, key)
        kept = data.size
    }

    // cup: allow-plain the clock around a run cannot be a step of it
    private inline fun seconds(work: () -> Unit): Double {
        val started = System.nanoTime()
        for (i in 0 until RUNS) work()
        return (System.nanoTime() - started) / 1e9
    }

    /** Microseconds for one run (the best of the repeats), and the time relative to the reference (the median). */
    fun measure(pipeline: Pipeline, input: Payload): Map<String, Any?> {
        val work = { kept = pipeline.run(input).toDict().size }
        repeat(WARM_UP) {
            seconds(::reference)
            seconds(work)
        }
        val times = List(REPEATS) { seconds(::reference) to seconds(work) }
        return mapOf(
            "us_per_run" to times.minOf { it.second } / RUNS * 1e6,
            "relative" to times.map { it.second / it.first }.sorted()[REPEATS / 2],
            "output" to pipeline.run(input).toDict(),
        )
    }

    private val KEYS = List(10) { "k$it" }
}
