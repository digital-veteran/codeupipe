// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Function
import codeupipe.syntax.Range
import codeupipe.syntax.Role
import codeupipe.syntax.Type
import codeupipe.syntax.Variable
import codeupipe.syntax.roleOf

/**
 * Finds a declaration of the top level by its name, as the code of a file sees it: an import comes first, then the package
 * of the file, then an import of a whole package. A private declaration is seen in its own file only.
 */
class SourceIndex(private val files: List<SourceFile>) {
    class Found<T>(val file: SourceFile, val declared: T)

    /** A function, a type, a constant or an alias of the top level, that code can use. */
    class Unit(
        val file: SourceFile,
        val all: Range,
        val nameAt: Int,
        val modifiers: List<String>,
        val isExtension: Boolean = false,
        /** A variable that is not a constant, or an object with one. */
        val isVariable: Boolean = false,
        val role: Role? = null,
    )

    /** The packages of the files, the longest first. */
    val packages: List<List<String>> = files.map { it.declarations.packageName }.filter { it.isNotEmpty() }.distinct()
        .map { it.split('.') }.sortedByDescending { it.size }

    /** The tokens of "shop.steps." at a token, or an empty range. A name of that package comes after them. */
    fun packageAt(file: SourceFile, token: Int): Range {
        val name = packages.firstOrNull { parts ->
            parts.indices.all { file.code.at(token + 2 * it).at(parts[it]) && file.code.at(token + 2 * it + 1).at(".") } &&
                files.any { it.declarations.packageName == parts.joinToString(".") && all(it, file.code.at(token + 2 * parts.size).text).isNotEmpty() }
        }
        return Range(token, token + 2 * (name?.size ?: 0))
    }

    /** "shop.steps" for the name after "shop.steps.", or null. */
    fun packageBefore(file: SourceFile, token: Int): String? {
        val sizes = packages.map { 2 * it.size }.distinct()
        val range = sizes.filter { token >= it }.map { packageAt(file, token - it) }.firstOrNull { !it.isEmpty && it.last == token }
        return range?.let { file.code.code(Range(it.first, it.last - 1)) }
    }

    // What the code of a file means by a name. in: the package that the code writes before the name.
    // cup: allow-plain shared by the Filters: it finds a declaration
    private fun <T> seen(name: String, from: SourceFile, packageName: String?, pick: (SourceFile) -> List<T>, modifiers: (T) -> List<String>): List<Found<T>> {
        val home = from.home
        val found = files.flatMap { file ->
            pick(file).filter { file === home || "private" !in modifiers(it) }.map { Found(file, it) }
        }
        val inside = { wanted: String -> found.filter { it.file.declarations.packageName == wanted } }
        if (packageName != null) return inside(packageName)
        val imports = home.declarations.imports
        val named = imports.firstOrNull { it.name == name }
        if (named != null) return if (named.path.substringAfterLast('.') == name) inside(named.path.substringBeforeLast('.', "")) else emptyList()
        return inside(home.declarations.packageName).ifEmpty {
            found.filter { one -> imports.any { it.path == "${one.file.declarations.packageName}.*" } }
        }
    }

    fun type(name: String, from: SourceFile, packageName: String? = null): Found<Type>? =
        single(name, seen(name, from, packageName, { file -> file.declarations.types.filter { it.name == name } }, Type::modifiers))

    /** A type of any of the files: that of the command. */
    fun type(name: String): Found<Type>? =
        single(name, files.flatMap { file -> file.declarations.types.filter { it.name == name }.map { Found(file, it) } })

    // cup: allow-plain shared by the Filters: it finds a declaration
    private fun single(name: String, found: List<Found<Type>>): Found<Type>? {
        if (found.size > 1) {
            throw Refusal(found[1].file, found[1].declared.nameAt, "`$name` is declared two times. Give the files of one pipeline")
        }
        return found.firstOrNull()
    }

    fun variable(name: String, from: SourceFile, packageName: String? = null): Found<Variable>? = seen(
        name,
        from,
        packageName,
        { file -> file.declarations.variables.filter { it.name == name && !file.code.at(it.nameAt - 1).at(".") } },
        Variable::modifiers,
    ).firstOrNull()

    fun functions(name: String, from: SourceFile, packageName: String? = null): List<Found<Function>> =
        seen(name, from, packageName, { file -> file.declarations.functions.filter { it.name == name } }, Function::modifiers)

    /** A type of the files has a member with the name. */
    fun declaresMember(name: String): Boolean = files.any { file ->
        file.declarations.types.any { type ->
            type.functions.any { it.name == name } || type.variables.any { it.name == name } ||
                type.parameters.any { it.name == name && it.property }
        }
    }

    fun units(name: String, from: SourceFile, packageName: String? = null): List<Unit> =
        seen(name, from, packageName, { all(it, name) }, Unit::modifiers).map { it.declared }

    private fun all(file: SourceFile, name: String): List<Unit> {
        val all = file.declarations
        return all.types.filter { it.name == name }.map {
            Unit(file, it.all, it.nameAt, it.modifiers, isVariable = keepsState(file, it), role = all.roleOf(it))
        } + all.functions.filter { it.name == name }.map {
            Unit(file, it.all, it.nameAt, it.modifiers, isExtension = !it.receiver.isEmpty)
        } + all.variables.filter { it.name == name }.map {
            val extension = file.code.at(it.nameAt - 1).at(".")
            Unit(file, it.all, it.nameAt, it.modifiers, extension, isVariable = "var" in it.modifiers || keepsState(file, it.value))
        } + all.aliases.filter { it.name == name }.map { Unit(file, it.all, it.all.first, emptyList()) }
    }

    /** The path of an import is a declaration of the files. */
    fun has(path: String): Boolean {
        val packageName = path.substringBeforeLast('.', "")
        val name = path.substringAfterLast('.')
        return files.any { it.declarations.packageName == packageName && (name == "*" || all(it, name).isNotEmpty()) }
    }

    companion object {
        private val CHANGING = Regex(
            "mutable[A-Z]\\w*Of|\\w*(ArrayList|LinkedList|HashMap|HashSet|TreeMap|TreeSet|Deque|Queue|Stack|Array|StringBuilder|StringBuffer)|" +
                "arrayOf\\w*|\\w+ArrayOf|(array|hash|linked|sorted)\\w*(List|Map|Set)Of|Atomic\\w+|Random",
        )

        /** The value can change: "mutableListOf()". */
        fun keepsState(file: SourceFile, value: Range): Boolean =
            value.indices.any { file.code.at(it).isWord && CHANGING.matches(file.code.at(it).text) }

        /** The type has a member that all of its uses share, and that can change. */
        private fun keepsState(file: SourceFile, type: Type): Boolean {
            val shared = type.keyword == "object" && type.variables.any { "var" in it.modifiers || keepsState(file, it.value) }
            return shared || type.types.any { keepsState(file, it) }
        }
    }
}
