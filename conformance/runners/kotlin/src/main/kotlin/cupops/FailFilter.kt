package cupops

import codeupipe.Filter
import codeupipe.Payload

class FailFilter(private val message: String) : Filter {
    override fun call(payload: Payload): Unit = throw IllegalStateException(message)
}
