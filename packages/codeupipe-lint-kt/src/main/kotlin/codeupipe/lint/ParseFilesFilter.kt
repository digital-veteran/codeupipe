// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf
import codeupipe.syntax.Scanner
import codeupipe.syntax.Source
import codeupipe.syntax.SyntaxError
import codeupipe.syntax.Tokenizer
import java.io.File
import java.io.IOException

/**
 * Reads each file: its tokens, its declarations and its markers. A file with a syntax error is a finding, CUP-I000.
 *
 * Reads files. Writes sources, findings, and errors for a file that cannot be read.
 */
class ParseFilesFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        for (path in payload.files) {
            try {
                val code = Tokenizer.read(path, File(path).readText())
                payload.sources += LintSource(code, Scanner(code).file(), markersOf(code))
            } catch (error: SyntaxError) {
                payload.findings += Rule.I000.finding(path, error.line, error.col, "The file does not parse: ${error.message}")
            } catch (_: IOException) {
                payload.errors += "$path: cannot be read"
            }
        }
    }

    // Each line of a comment that starts with "cup: allow-...". Text in a string is not a comment.
    private fun markersOf(source: Source): List<Marker> = source.comments.flatMap { comment ->
        comment.text.split('\n').mapIndexedNotNull { i, line ->
            val found = MARKER.find(line) ?: return@mapIndexedNotNull null
            val col = found.groups[1]!!.value.length + if (i == 0) comment.col else 1
            Marker(comment.line + i, col, found.groupValues[2], i > 0 || comment.alone)
        }
    }

    private companion object {
        val MARKER = Regex("^([ \t]*[/*]*[ \t]*)cup:[ \t]*(allow-[A-Za-z0-9-]*)")
    }
}
