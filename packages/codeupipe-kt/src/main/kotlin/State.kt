// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

import kotlin.time.Duration

/** An error that [State] keeps: the label of the step that failed, and the exception. */
class StepFailure(val label: String, val error: Exception)

/**
 * State records what happened in one run: the steps that executed, the steps that a Valve skipped, the errors, and the
 * time of each step when timing is on.
 *
 * A State belongs to one run. Give one to run, or read the State of the run that started last with
 * [PipelineOf.state]. A failed run keeps the steps that completed before the failure.
 */
class State {
    internal val executedLabels = ArrayList<String>()
    internal val skippedLabels = ArrayList<String>()
    internal val failures = ArrayList<StepFailure>()
    internal val times = LinkedHashMap<String, Duration>()

    val executed: List<String> get() = executedLabels
    val skipped: List<String> get() = skippedLabels
    val errors: List<StepFailure> get() = failures

    /** The time of each step, by label, when timing is on. */
    val timings: Map<String, Duration> get() = times
}
