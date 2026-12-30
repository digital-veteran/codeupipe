// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.FilterOf
import codeupipe.syntax.SyntaxError
import codeupipe.syntax.Tokenizer
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.nio.file.Files

/**
 * Reads the Kotlin files under the paths. A directory whose name starts with ".", the build directory of a Gradle project
 * and a link to a directory are not read.
 *
 * Reads paths. Writes sources.
 */
class ReadSourcesFilter : FilterOf<CompileRun> {
    override fun call(payload: CompileRun) {
        val files = payload.paths.flatMap { path ->
            val root = File(path)
            if (!root.exists()) throw FileNotFoundException("$path: no such file or directory")
            root.walkTopDown().onEnter { it == root || !(isSkipped(it) || Files.isSymbolicLink(it.toPath())) }
                .onFail { directory, _ -> throw IOException("${directory.path}: cannot be read") }
                .filter { it.isFile && it.extension == "kt" }.map { it.normalize() }.sorted()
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

    private fun isSkipped(directory: File): Boolean =
        directory.name.startsWith(".") || (directory.name == "build" && BUILD_FILES.any { directory.resolveSibling(it).exists() })

    private companion object {
        val BUILD_FILES = listOf("build.gradle.kts", "build.gradle", "settings.gradle.kts", "settings.gradle")
    }
}
