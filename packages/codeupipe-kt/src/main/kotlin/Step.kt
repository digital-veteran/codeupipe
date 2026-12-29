// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** A step of a pipeline: its label, and what it runs. */
internal class Step<P>(val label: String, val work: Work<P>)

/** What a step runs. An async one has the methods that can wait. */
internal sealed interface Work<P> {
    class Sync<P>(val filter: FilterOf<P>) : Work<P>
    class Async<P>(val filter: AsyncFilterOf<P>) : Work<P>
    class Valve<P>(val predicate: PredicateOf<P>, val filter: Work<P>) : Work<P>
    class Observe<P>(val tap: TapOf<P>) : Work<P>
    class ObserveAsync<P>(val tap: AsyncTapOf<P>) : Work<P>
    class Nested<P : PipelineData<P>>(val pipeline: PipelineOf<P>) : Work<P>
}
