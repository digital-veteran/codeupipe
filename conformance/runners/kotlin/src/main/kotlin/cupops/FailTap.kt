package cupops

import codeupipe.Payload
import codeupipe.Tap

class FailTap(private val message: String) : Tap {
    override fun observe(payload: Payload): Unit = throw IllegalStateException(message)
}
