// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf
import org.yaml.snakeyaml.LoaderOptions
import org.yaml.snakeyaml.Yaml
import org.yaml.snakeyaml.constructor.DuplicateKeyException
import org.yaml.snakeyaml.constructor.SafeConstructor
import org.yaml.snakeyaml.error.YAMLException
import java.io.File
import java.io.IOException

/**
 * Reads the layout, in YAML or JSON (JSON is YAML). A key that is two times in one mapping is refused.
 *
 * Reads root and layoutPath. Writes layout.
 */
class ReadLayoutFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        val name = "The layout ${payload.layoutPath}"
        val text = try {
            File(payload.root).resolve(payload.layoutPath).readText()
        } catch (_: IOException) {
            throw Refusal("$name cannot be read: there is no such file.")
        }
        val options = LoaderOptions().apply { isAllowDuplicateKeys = false }
        val layout = try {
            Yaml(SafeConstructor(options)).load<Any?>(text)
        } catch (error: DuplicateKeyException) {
            val line = error.problemMark.line + 1
            val key = error.problem.substringAfter("key ")
            throw Refusal("$name, line $line has the key $key two times in one mapping. Keep one.")
        } catch (error: YAMLException) {
            throw Refusal("$name cannot be read: ${error.message}")
        }
        if (layout !is Map<*, *>) {
            throw Refusal("$name is not a mapping. It starts with keys such as lang: and components:.")
        }
        payload.layout = layout.entries.associate { (key, value) -> key.toString() to value }
    }
}
