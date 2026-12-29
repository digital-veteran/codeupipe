// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Payload
import codeupipe.Tap

class NoopTap : Tap {
    override fun observe(payload: Payload) = Unit
}
