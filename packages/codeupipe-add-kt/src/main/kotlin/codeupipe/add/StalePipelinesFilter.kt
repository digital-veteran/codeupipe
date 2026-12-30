// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf
import codeupipe.syntax.Range
import codeupipe.syntax.Scanner
import codeupipe.syntax.SyntaxError
import codeupipe.syntax.Tokenizer
import java.io.File
import java.io.IOException

/**
 * Finds the pipeline files that were kept, and whose steps are not those of the layout. A step is its call and the class
 * names in it, in order: the arguments and the comments do not count.
 *
 * Reads root, components and kept. Writes stale.
 */
class StalePipelinesFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        payload.stale = payload.components
            .filter { it.kind == "pipeline" && it.componentPath in payload.kept }
            .filter { !hasSteps(textOf(File(payload.root).resolve(it.componentPath)), it.calls) }
            .map { it.componentPath }
    }

    // A file that cannot be read has no steps to see.
    private fun textOf(file: File): String = try {
        file.readText()
    } catch (_: IOException) {
        ""
    }

    internal fun hasSteps(text: String, calls: List<StepCall>): Boolean = try {
        stepsOf(text) == calls
    } catch (_: SyntaxError) {
        false
    }

    private fun stepsOf(text: String): List<StepCall> {
        val source = Tokenizer.read("", text)
        val scanner = Scanner(source)
        val found = source.tokens.indices.filter { source.at(it).text in METHODS && source.at(it + 1).at("(") }
        return found.map { i ->
            val given = scanner.split(Range(i + 2, source.pair(i + 1)))
            // The class is the last name before "(" or "<".
            val types = given.map { part ->
                val end = part.indices.firstOrNull { source.at(it).at("(", "<") } ?: part.last
                source.at(end - 1).text
            }
            StepCall(source.at(i).text, types)
        }
    }

    private companion object {
        val METHODS = setOf("addFilter", "addValve", "addTap", "addPipeline", "useHook")
    }
}
