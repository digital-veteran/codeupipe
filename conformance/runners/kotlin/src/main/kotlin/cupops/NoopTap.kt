package cupops

import codeupipe.Payload
import codeupipe.Tap

class NoopTap : Tap {
    override fun observe(payload: Payload) = Unit
}
