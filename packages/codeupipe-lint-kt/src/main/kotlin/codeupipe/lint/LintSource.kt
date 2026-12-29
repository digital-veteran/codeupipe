// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

import codeupipe.syntax.Declarations
import codeupipe.syntax.Function
import codeupipe.syntax.Source
import codeupipe.syntax.Type
import codeupipe.syntax.roleOf
import java.io.File

/** A class or an object at the top level of a file that is a primitive. role is "Filter", "Tap" and so on. */
class Primitive(val role: String, val type: Type)

/** A file that was read: its tokens, what it declares, and its markers. */
class LintSource(val code: Source, val declarations: Declarations, val markers: List<Marker>) {
    val primitives: List<Primitive> = declarations.types.mapNotNull { type -> roleOf(type)?.let { Primitive(it, type) } }

    /** A file of tests: in src/test, or its name ends with Test or Tests. */
    val isTest: Boolean
        get() {
            val file = File(code.path)
            val name = file.nameWithoutExtension
            return name.endsWith("Test") || name.endsWith("Tests") || "src/test/" in "/${file.invariantSeparatorsPath}"
        }

    /** The role that a class has, or null for one that is not a primitive. */
    fun roleOf(type: Type): String? = declarations.roleOf(type)?.name

    /** The methods of the primitives of the file, each with the primitive. */
    fun stepMethods(vararg roles: String): List<Pair<Primitive, Function>> =
        primitives.filter { it.role in roles }.flatMap { one -> one.type.functions.map { one to it } }.filter { it.second.body != null }
}
