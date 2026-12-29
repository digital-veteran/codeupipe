// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/** What a class is to codeupipe, from its supertypes. */
data class Role(
    /** "Filter", "Tap", "Predicate", "Hook" or "Pipeline". */
    val name: String,
    /** AsyncFilter, AsyncTap or AsyncHook. */
    val waits: Boolean,
    /** FilterOf<Order>: data of its own. */
    val ofOwnData: Boolean,
)

private val ROLES = setOf("Filter", "Tap", "Predicate", "Hook", "Pipeline")

/** The role of a class of the file. It is null for a plain class, and for a Filter that is imported from another library. */
fun Declarations.roleOf(type: Type): Role? = type.supertypes.firstNotNullOfOrNull { supertype ->
    val path = imports.firstOrNull { it.name == supertype.name }?.path ?: supertype.name
    val other = '.' in path && !path.startsWith("codeupipe.")
    val name = path.substringAfterLast('.')
    val role = name.removePrefix("Async").removeSuffix("Of")
    if (role in ROLES && !other) Role(role, name.startsWith("Async"), name.endsWith("Of")) else null
}
