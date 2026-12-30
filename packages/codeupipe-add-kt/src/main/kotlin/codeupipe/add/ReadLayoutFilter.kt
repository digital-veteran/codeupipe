// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf
import org.yaml.snakeyaml.DumperOptions
import org.yaml.snakeyaml.LoaderOptions
import org.yaml.snakeyaml.Yaml
import org.yaml.snakeyaml.constructor.DuplicateKeyException
import org.yaml.snakeyaml.constructor.SafeConstructor
import org.yaml.snakeyaml.error.YAMLException
import org.yaml.snakeyaml.nodes.Tag
import org.yaml.snakeyaml.representer.Representer
import org.yaml.snakeyaml.resolver.Resolver
import java.io.File
import java.io.IOException
import java.util.regex.Pattern

/**
 * Reads the layout, in YAML or JSON (JSON is YAML). A key that is two times in one mapping is refused, and a layout that
 * has itself in it, by an alias. The types are those of YAML 1.2: "yes" and "2026-01-02" are texts.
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
            val dumper = DumperOptions()
            Yaml(SafeConstructor(options), Representer(dumper), dumper, options, Types()).load<Any?>(text)
        } catch (error: DuplicateKeyException) {
            val line = error.problemMark.line + 1
            val key = error.problem.substringAfter("key ")
            throw Refusal("$name, line $line has the key $key two times in one mapping. Keep one.")
        } catch (error: YAMLException) {
            throw Refusal("$name cannot be read: ${error.message}")
        }
        if (size(layout, 0) > MOST) throw Refusal("$name cannot be read: it is too large, or has itself in it.")
        if (layout !is Map<*, *>) {
            throw Refusal("$name is not a mapping. It starts with keys such as lang: and components:.")
        }
        payload.layout = layout.entries.associate { (key, value) -> key.toString() to value }
    }

    // The number of values. It stops soon after MOST, and a value that has itself in it is too deep.
    private fun size(value: Any?, depth: Int): Int {
        if (depth > 50) return MOST + 1
        val inside = when (value) {
            // Not a set: the hash of a value that has itself in it has no end.
            is Map<*, *> -> value.keys.toList() + value.values
            is Collection<*> -> value
            else -> return 1
        }
        var sum = 1
        for (one in inside) {
            sum += size(one, depth + 1)
            if (sum > MOST) break
        }
        return sum
    }

    private class Types : Resolver() {
        override fun addImplicitResolvers() {
            addImplicitResolver(Tag.BOOL, Pattern.compile("true|True|TRUE|false|False|FALSE"), "tTfF")
            addImplicitResolver(Tag.INT, Pattern.compile("[-+]?(0|[1-9][0-9]*)"), "-+0123456789")
            addImplicitResolver(Tag.FLOAT, Pattern.compile("[-+]?(\\.[0-9]+|[0-9]+(\\.[0-9]*)?)([eE][-+]?[0-9]+)?"), "-+.0123456789")
            addImplicitResolver(Tag.MERGE, Pattern.compile("<<"), "<")
            addImplicitResolver(Tag.NULL, Pattern.compile("~|null|Null|NULL"), "~nN")
            addImplicitResolver(Tag.NULL, Pattern.compile(""), null)
        }
    }

    private companion object {
        const val MOST = 100_000
    }
}
