// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/** The tokens from first up to and without last. */
data class Range(val first: Int, val last: Int) {
    val isEmpty: Boolean get() = first >= last
    val size: Int get() = last - first
    val indices: IntRange get() = first until last

    operator fun contains(index: Int): Boolean = index in first until last
}
