package cupops

import codeupipe.Filter
import codeupipe.Payload

class RunAgainFilter(private val sink: Sink, private val input: Map<String, Any?>) : Filter {
    override fun call(payload: Payload) {
        if (payload.get("inner") != true) sink.runAgain(input)
    }
}
