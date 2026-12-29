// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Type

/** A step as the pipeline makes it: AtLeastPredicate("qty", 10.0). */
class StepUse(
    val file: SourceFile,
    val type: Type,
    /** The arguments, as code: "10.0", or "minimum = 10.0". */
    val arguments: List<String>,
    /** The place where it is made. */
    val madeIn: SourceFile,
    val madeAt: Int,
    /** It is an AsyncFilter, an AsyncTap or an AsyncHook. */
    val waits: Boolean,
) {
    /** The code that makes it in the module (LowerStepsFilter). */
    var lowered: String = ""
}

/** KeyPredicate("price", KeyType.NUMBER). type is ANY for a key that is only there. */
class KeyAsk(val key: String, val type: String) {
    /** The ask, as code (LowerStepsFilter). */
    var lowered: String = ""
}

/** A step of a pipeline: a step, a step with a question, or a nested pipeline. */
class PlannedStep(
    val label: String,
    val step: StepUse? = null,
    val isTap: Boolean = false,
    val predicate: StepUse? = null,
    val ask: KeyAsk? = null,
    val nested: PipelinePlan? = null,
)

class PipelinePlan(val name: String, val steps: List<PlannedStep>, val hooks: List<StepUse>) {
    /** Each step and predicate in the order of the run, with those of the nested pipelines, and then the Hooks. */
    val uses: List<StepUse>
        get() = steps.flatMap { listOfNotNull(it.predicate, it.step) + it.nested?.uses.orEmpty() } + hooks

    val asks: List<KeyAsk> get() = steps.flatMap { listOfNotNull(it.ask) + it.nested?.asks.orEmpty() }

    /** The run has a step that can wait. */
    val waits: Boolean get() = uses.any { it.waits }
}
