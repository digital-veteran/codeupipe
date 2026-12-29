// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.FilterOf
import java.io.File

/**
 * Gives the Kotlin files (.kt) under the given paths, in the order of their names.
 *
 * It skips the directories testdata, vendor, third_party and node_modules, each directory whose name starts with "." or
 * "_", and the build directory of a Gradle project.
 *
 * Reads paths. Writes files, and errors for a path that is not there.
 */
class CollectFilesFilter : FilterOf<LintRun> {
    override fun call(payload: LintRun) {
        val roots = payload.paths.map { File(it) }
        payload.errors += roots.filter { !it.exists() }.map { "${it.path}: no such file or directory" }
        payload.files = roots.flatMap { root ->
            root.walkTopDown().onEnter { it == root || !skipped(it) }.filter { it.isFile && it.extension == "kt" }
                .map { it.normalize().invariantSeparatorsPath }.sorted()
        }
    }

    private fun skipped(directory: File): Boolean {
        val name = directory.name
        val built = name == "build" && BUILD_FILES.any { directory.resolveSibling(it).exists() }
        return built || name in SKIPPED || name[0] in "._"
    }

    private companion object {
        val SKIPPED = setOf("testdata", "vendor", "third_party", "node_modules")
        val BUILD_FILES = listOf("build.gradle.kts", "build.gradle", "settings.gradle.kts", "settings.gradle")
    }
}
