// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import Codeupipe

/// Prints each step as it starts.
struct PrintStepsHook: Hook {
    func before(_ step: String, _ payload: Payload) {
        if !step.isEmpty { print("  \(step)") }
    }
}
