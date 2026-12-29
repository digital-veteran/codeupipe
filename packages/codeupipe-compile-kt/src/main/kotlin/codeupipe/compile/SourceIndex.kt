// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Function
import codeupipe.syntax.Range
import codeupipe.syntax.Role
import codeupipe.syntax.Type
import codeupipe.syntax.Variable
import codeupipe.syntax.roleOf

/** Finds a declaration of the top level by its name, in all the files. */
class SourceIndex(private val files: List<SourceFile>) {
    class Found<T>(val file: SourceFile, val declared: T)

    /** A function, a type, a constant or an alias of the top level, that code can use. */
    class Unit(
        val file: SourceFile,
        val all: Range,
        val nameAt: Int,
        val isExtension: Boolean = false,
        /** A variable that is not a constant. */
        val isVariable: Boolean = false,
        val role: Role? = null,
    )

    /** The packages of the files, the longest first. */
    val packages: List<List<String>> = files.map { it.declarations.packageName }.filter { it.isNotEmpty() }.distinct()
        .map { it.split('.') }.sortedByDescending { it.size }

    /** The tokens of "shop.steps." at a token, or an empty range. */
    fun packageAt(file: SourceFile, token: Int): Range {
        val name = packages.firstOrNull { parts ->
            parts.indices.all { file.code.at(token + 2 * it).at(parts[it]) && file.code.at(token + 2 * it + 1).at(".") }
        }
        return Range(token, token + 2 * (name?.size ?: 0))
    }

    /** The token is the name after "shop.steps.". */
    fun isAfterPackage(file: SourceFile, token: Int): Boolean =
        packages.any { token >= 2 * it.size && packageAt(file, token - 2 * it.size).last == token }

    // cup: allow-plain shared by the Filters: it finds a declaration
    fun type(name: String): Found<Type>? {
        val found = files.flatMap { file -> file.declarations.types.filter { it.name == name }.map { Found(file, it) } }
        if (found.size > 1) {
            throw Refusal(found[1].file, found[1].declared.nameAt, "`$name` is declared two times. Give the files of one pipeline")
        }
        return found.firstOrNull()
    }

    fun variable(name: String): Found<Variable>? =
        files.firstNotNullOfOrNull { file -> file.declarations.variables.firstOrNull { it.name == name }?.let { Found(file, it) } }

    fun functions(name: String): List<Found<Function>> =
        files.flatMap { file -> file.declarations.functions.filter { it.name == name }.map { Found(file, it) } }

    /** A type of the files has a member with the name. */
    fun declaresMember(name: String): Boolean = files.any { file ->
        file.declarations.types.any { type ->
            type.functions.any { it.name == name } || type.variables.any { it.name == name } ||
                type.parameters.any { it.name == name && it.property }
        }
    }

    fun units(name: String): List<Unit> = files.flatMap { file ->
        val all = file.declarations
        all.types.filter { it.name == name }.map { Unit(file, it.all, it.nameAt, role = all.roleOf(it)) } +
            all.functions.filter { it.name == name }.map { Unit(file, it.all, it.nameAt, isExtension = !it.receiver.isEmpty) } +
            all.variables.filter { it.name == name }.map {
                val extension = file.code.at(it.nameAt - 1).at(".")
                Unit(file, it.all, it.nameAt, extension, isVariable = "var" in it.modifiers || keepsState(file, it.value))
            } +
            all.aliases.filter { it.name == name }.map { Unit(file, it.all, it.all.first) }
    }

    /** The path of an import is a declaration of the files. */
    fun has(path: String): Boolean {
        val packageName = path.substringBeforeLast('.', "")
        val name = path.substringAfterLast('.')
        return files.any { it.declarations.packageName == packageName } && (name == "*" || units(name).isNotEmpty())
    }

    companion object {
        private val CHANGING = Regex("mutable[A-Z]\\w*Of|\\w*(ArrayList|HashMap|HashSet|TreeMap|Deque|Queue)|Atomic\\w+|StringBuilder|Random")

        /** The value can change: "mutableListOf()". */
        fun keepsState(file: SourceFile, value: Range): Boolean =
            value.indices.any { file.code.at(it).isWord && CHANGING.matches(file.code.at(it).text) }
    }
}
