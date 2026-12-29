// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.FilterOf
import codeupipe.syntax.SyntaxError
import codeupipe.syntax.Tokenizer
import java.io.File
import java.io.FileNotFoundException

/**
 * Reads the Kotlin files under the paths.
 *
 * Reads paths. Writes sources.
 */
class ReadSourcesFilter : FilterOf<CompileRun> {
    override fun call(payload: CompileRun) {
        val files = payload.paths.flatMap { path ->
            val root = File(path)
            if (!root.exists()) throw FileNotFoundException("$path: no such file or directory")
            root.walkTopDown().filter { it.isFile && it.extension == "kt" }.map { it.normalize() }.sorted()
        }
        payload.sources = files.distinct().map { file ->
            val path = file.invariantSeparatorsPath
            try {
                SourceFile(Tokenizer.read(path, file.readText().replace("\r\n", "\n")))
            } catch (error: SyntaxError) {
                throw Refusal("$path:${error.line}:${error.col}: ${error.message}")
            }
        }
    }
}
