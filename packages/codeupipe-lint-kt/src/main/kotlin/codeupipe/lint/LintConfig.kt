// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.syntax.JsonReader
import java.io.File

/** The lint section of the file that holds the settings of the project's tools. */
data class LintConfig(
    val paths: List<String> = emptyList(),
    val exclude: List<String> = emptyList(),
    val disable: List<String> = emptyList(),
) {
    companion object {
        const val NAME = "cup.config.json"

        /**
         * Reads the lint section of the file at path, or gives null when the file is not there. A key of the section that
         * the linter does not read is an error, so the file cannot hold a setting that does nothing. Other sections of the
         * file are for other tools.
         */
        // cup: allow-plain the edge of the program: it reads a file before the pipeline runs
        fun read(path: String): LintConfig? {
            val file = File(path)
            if (!file.exists()) return null
            val root = try {
                JsonReader.read(file.readText())
            } catch (error: IllegalArgumentException) {
                throw IllegalArgumentException("$path is not valid JSON: ${error.message}")
            }
            require(root is Map<*, *>) { "$path must hold a JSON object" }
            val section = root["lint"] ?: emptyMap<String, Any?>()
            require(section is Map<*, *>) { "$path: lint must be an object" }
            for ((key, value) in section) {
                require(key in KEYS) { "$path: lint: unknown key '$key' (the keys are ${KEYS.joinToString(", ")})" }
                require(value is List<*> && value.all { it is String }) { "$path: lint.$key must be a list of strings" }
            }
            val list = { key: String -> (section[key] as? List<*>).orEmpty().map { it as String } }
            return LintConfig(list("paths"), list("exclude"), list("disable"))
        }

        private val KEYS = listOf("paths", "exclude", "disable")
    }
}
