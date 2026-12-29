// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package cupops

import codeupipe.State

/** What the steps of one case leave outside of the payload. */
class Sink {
    val taps = ArrayList<Any?>()
    val innerStates = ArrayList<State>()

    /** Runs the pipeline of the case again. */
    var runAgain: (Map<String, Any?>) -> Unit = {}
}
