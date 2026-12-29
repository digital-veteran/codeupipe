// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf
import java.io.File

/**
 * Drops the files that match a glob of exclude (cup.config.json and --exclude).
 *
 * A glob follows Python's fnmatch, as in the other linters. "*" is any text, a "/" too. "?" is one character. "[abc]" is
 * one of the characters, "[a-z]" is a range, and "[!a]" is any character but those.
 *
 * Reads exclude and files. Writes files.
 */
class DropExcludedFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        val globs = payload.exclude.map { regexOf(it.replace(File.separatorChar, '/')) }
        payload.files = payload.files.filter { file -> globs.none { it.matches(file) } }
    }

    internal fun regexOf(glob: String): Regex {
        val out = StringBuilder()
        var i = 0
        while (i < glob.length) {
            // With no "]" the bracket is a plain character.
            val end = if (glob[i] == '[') glob.indexOf(']', i + 2) else -1
            when {
                end > 0 -> {
                    val set = glob.substring(i + 1, end).replace("\\", "\\\\").replace("[", "\\[").replace("^", "\\^").replace("&", "\\&")
                    out.append('[').append(if (set[0] == '!') "^" + set.drop(1) else set).append(']')
                    i = end
                }
                glob[i] == '*' -> out.append(".*")
                glob[i] == '?' -> out.append('.')
                else -> out.append(Regex.escape(glob[i].toString()))
            }
            i++
        }
        return Regex(out.toString(), RegexOption.DOT_MATCHES_ALL)
    }
}
