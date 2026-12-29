// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.Payload
import codeupipe.Tap

class RecordTap(private val sink: Sink, private val key: String) : Tap {
    override fun observe(payload: Payload) {
        sink.taps.add(payload.get(key))
    }
}
