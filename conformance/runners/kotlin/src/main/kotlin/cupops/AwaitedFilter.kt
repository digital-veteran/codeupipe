// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.AsyncFilter
import codeupipe.Filter
import codeupipe.Payload

/** A Filter as an async one, which waits first. */
class AwaitedFilter(private val filter: Filter) : AsyncFilter {
    override suspend fun call(payload: Payload) {
        yieldOnce()
        filter.call(payload)
    }
}
