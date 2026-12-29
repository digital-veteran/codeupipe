// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.PipelineData

/** What the lint pipeline carries from step to step: the input of a run, and what each step adds. */
data class LintRun(
    /** The files or directories to check. */
    var paths: List<String> = emptyList(),
    /** Globs. A file that matches one is not checked. */
    var exclude: List<String> = emptyList(),
    /** The rule ids that are switched off. */
    var disable: List<String> = emptyList(),
    /** A warning fails the run too. */
    var strict: Boolean = false,
    /** The Kotlin files under paths (CollectFilesFilter). */
    var files: List<String> = emptyList(),
    /** The files that were read (ParseFilesFilter). */
    var sources: List<LintSource> = emptyList(),
    var findings: List<Finding> = emptyList(),
    /** The findings that a comment allowed (ApplySuppressionsFilter). */
    var suppressed: List<Finding> = emptyList(),
    /** Each comment that allowed a finding. */
    var usedMarkers: Set<Marker> = emptySet(),
    /** Each path that could not be read: the check is not complete. */
    var errors: List<String> = emptyList(),
    /** The text for stdout and for stderr (FormatReportFilter). */
    var report: String = "",
    var errorReport: String = "",
    /** 0 for no findings, 1 for findings, 2 when a path could not be read. */
    var exitCode: Int = 0,
) : PipelineData<LintRun> {
    override fun copy(): LintRun = copy(paths = paths)
}
