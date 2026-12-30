// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf
import java.io.File

/**
 * Gives each component its class name, its package and the paths of its two files (conformance/ADD.md, "Names").
 *
 * The package is the part of the directory after src/main/kotlin, or after src when there is no such directory. The test is in the same package, under
 * src/test/kotlin.
 *
 * Reads directory and components. Writes typeName, packageName, componentPath and testPath of each component.
 */
class NameComponentsFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        val directory = File(payload.directory).normalize().invariantSeparatorsPath
        val parts = directory.split('/').filter { it.isNotEmpty() }
        // "src/main/kotlin", or the same of another set of sources: "src/jvmMain/kotlin".
        val set = parts.indices.lastOrNull { parts[it] == "src" && parts.getOrNull(it + 2) in LANGUAGES } ?: -1
        val source = if (set < 0) parts.lastIndexOf("src") else set
        val inside = if (source < 0) emptyList() else parts.drop(source + if (set < 0) 1 else 3)
        val start = if (directory.startsWith("/")) "/" else ""
        val module = if (source < 0) "" else start + parts.take(source).joinToString("") { "$it/" }
        val seen = HashMap<String, String>()
        val files = HashMap<String, Component>()
        payload.components = payload.components.map { component ->
            val type = typeName(component.kind, component.name)
            seen.put(type, component.name)?.let { throw Refusal("Two components are $type: $it and ${component.name}.") }
            // HTTPGet and HttpGet are two classes, and one file on Windows and on macOS.
            files.put(type.lowercase(), component)?.let {
                throw Refusal("Two components have the file $type.kt on some systems: ${it.name} and ${component.name}.")
            }
            component.copy(
                typeName = type,
                packageName = inside.joinToString(".") { if (NAME.matches(it) && it !in KEYWORDS) it else "`$it`" },
                componentPath = if (directory.isEmpty()) "$type.kt" else "$directory/$type.kt",
                testPath = module + "src/test/kotlin/" + inside.joinToString("") { "$it/" } + "${type}Test.kt",
            )
        }
    }

    internal fun typeName(kind: String, name: String): String {
        val role = when (kind) {
            in KINDS -> kind.replaceFirstChar(Char::uppercaseChar)
            "valve" -> throw Refusal(
                "A Valve is not a type. Make a Predicate and a Filter, and join them with add_valve(predicate, filter), which is addValve.",
            )
            "payload", "state" -> throw Refusal(
                "The runtime makes the ${kind.replaceFirstChar(Char::uppercaseChar)}. A user does not write one.",
            )
            else -> throw Refusal("Unknown kind \"$kind\". The kinds are: ${KINDS.joinToString(", ")}.")
        }
        if (!Regex("[A-Za-z][A-Za-z0-9_-]*").matches(name)) {
            throw Refusal("The name \"$name\" cannot be used. A name starts with a letter, and has only letters, digits, _ and -.")
        }
        val out = name.split('_', '-').joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
        if (out == role) {
            throw Refusal(
                "The name \"$name\" is only the role, and the runtime has a type $role. Give the component a name of its own, such as Discount.",
            )
        }
        return if (out.endsWith(role)) out else out + role
    }

    private companion object {
        val LANGUAGES = setOf("kotlin", "java")
        val KINDS = listOf("filter", "predicate", "tap", "hook", "pipeline")
        val NAME = Regex("[A-Za-z_][A-Za-z0-9_]*")
        val KEYWORDS = setOf(
            "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in", "interface", "is", "null",
            "object", "package", "return", "super", "this", "throw", "true", "try", "typealias", "typeof", "val", "var", "when",
            "while",
        )
    }
}
