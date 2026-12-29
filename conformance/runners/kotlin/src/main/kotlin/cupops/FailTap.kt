// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Payload
import codeupipe.Tap

class FailTap(private val message: String) : Tap {
    override fun observe(payload: Payload): Unit = throw IllegalStateException(message)
}
