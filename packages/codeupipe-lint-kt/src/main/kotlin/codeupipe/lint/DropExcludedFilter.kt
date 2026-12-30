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
            // A "]" that comes first is one of the characters. With no "]" the bracket is a plain character.
            val end = if (glob[i] == '[') glob.indexOf(']', i + if (glob.startsWith("[!", i)) 3 else 2) else -1
            when {
                end > 0 -> {
                    out.append(oneOf(glob.substring(i + 1, end)))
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

    // The inside of the brackets. A range that goes down, as "z-a", has no character in it.
    private fun oneOf(set: String): String {
        val other = set.startsWith('!')
        val given = if (other) set.drop(1) else set
        val out = StringBuilder()
        var i = 0
        while (i < given.length) {
            val last = if (i + 2 < given.length && given[i + 1] == '-') i + 2 else i
            if (given[i] <= given[last]) out.append("\\x{%x}-\\x{%x}".format(given[i].code, given[last].code))
            i = last + 1
        }
        return if (out.isEmpty()) (if (other) "." else "(?!)") else "[${if (other) "^" else ""}$out]"
    }
}
