// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

/** One finding, at a place. */
data class Finding(
    val path: String,
    val line: Int,
    val col: Int,
    val rule: Rule,
    val message: String,
    /** The line of the add... call around the finding. */
    val callLine: Int = line,
) {
    fun format(): String = "$path:$line:$col  ${rule.id} ${rule.slug}  $message"
}
