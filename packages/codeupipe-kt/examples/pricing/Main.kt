// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package pricing

import codeupipe.Payload

/** Runs the pipeline with a Hook and shows its State. */
fun main() {
    val pipeline = PricingPipeline()
    pipeline.useHook(PrintStepsHook())

    println("steps:")
    val result = pipeline.run(Payload("price" to 100, "qty" to 12))

    println("result:   ${result.toDict().toSortedMap()}")
    println("executed: ${pipeline.state.executed}")
    println("skipped:  ${pipeline.state.skipped}")
}
