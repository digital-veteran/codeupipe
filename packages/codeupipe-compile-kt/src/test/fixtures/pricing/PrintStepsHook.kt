// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricing

import codeupipe.Hook
import codeupipe.Payload

/** Prints each step before it runs. The pipeline itself has no label. */
class PrintStepsHook : Hook {
    override fun before(step: String, payload: Payload) {
        if (step.isNotEmpty()) println("  $step")
    }
}
