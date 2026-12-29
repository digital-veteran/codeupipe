// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe

/** Data that keeps lineage: the Pipeline gives it the label of each step, when lineage is on. */
interface Stamped {
    fun stamp(label: String)
}
