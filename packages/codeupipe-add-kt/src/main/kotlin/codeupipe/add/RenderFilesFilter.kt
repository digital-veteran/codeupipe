// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf

/**
 * Gives the text of the two files of each component. The component does nothing, and its test fails on purpose
 * (conformance/ADD.md).
 *
 * Reads components. Writes componentText and testText of each component.
 */
class RenderFilesFilter : FilterOf<AddRun> {
    /** What a new component of a kind says and has. */
    private class Template(val imports: List<String>, val says: String, val methods: String)

    override fun call(payload: AddRun) {
        payload.components = payload.components.map {
            it.copy(componentText = if (it.kind == "pipeline") pipeline(it) else step(it), testText = test(it))
        }
    }

    // The header, the package and the imports.
    private fun top(component: Component, says: String, imports: List<String>): String {
        val lines = "${component.typeName}: $says".lines().joinToString("\n") { "// $it".trimEnd() }
        val inPackage = if (component.packageName.isEmpty()) "" else "package ${component.packageName}\n\n"
        return "$lines\n$inPackage${imports.joinToString("") { "import $it\n" }}\n"
    }

    private fun says(component: Component): String =
        component.description.trimEnd().ifEmpty { "TODO: say what ${component.typeName} does." }

    private fun step(component: Component): String {
        val template = TEMPLATES.getValue(component.kind)
        val role = template.imports[0]
        return top(component, says(component), template.imports.map { "codeupipe.$it" }) +
            "/** ${component.typeName} is a $role: ${template.says}. */\n" +
            "class ${component.typeName} : $role {\n${template.methods}}\n"
    }

    private fun pipeline(component: Component): String {
        val top = top(component, says(component), listOf("codeupipe.Pipeline"))
        val type = component.typeName
        if (component.calls.isEmpty()) return "$top/** $type is a Pipeline with no steps yet. */\nclass $type : Pipeline()\n"
        val calls = component.calls.joinToString("") { call ->
            "        ${call.method}(${call.types.joinToString(", ") { "$it()" }})\n"
        }
        return "$top/** $type is a Pipeline: its steps come from the layout. */\nclass $type : Pipeline() {\n    init {\n$calls    }\n}\n"
    }

    private fun test(component: Component): String {
        val type = component.typeName
        return top(component.copy(typeName = "${type}Test"), "the acceptance case of $type.", listOf("kotlin.test.Test", "kotlin.test.fail")) +
            """
            class ${type}Test {
                @Test
                fun acceptance() {
                    $type()
                    fail("Write the acceptance case for $type.")
                }
            }
            """.trimIndent() + "\n"
    }

    private companion object {
        val TEMPLATES = mapOf(
            "filter" to Template(
                listOf("Filter", "Payload"),
                "it changes nothing yet",
                "    override fun call(payload: Payload) = Unit\n",
            ),
            "predicate" to Template(
                listOf("Predicate", "Payload"),
                "its answer is always no",
                "    override fun test(payload: Payload): Boolean = false\n",
            ),
            "tap" to Template(
                listOf("Tap", "Payload"),
                "it reads nothing yet",
                "    override fun observe(payload: Payload) = Unit\n",
            ),
            "hook" to Template(
                listOf("Hook", "Payload"),
                "it does nothing at each event",
                "    override fun before(step: String, payload: Payload) = Unit\n\n" +
                    "    override fun after(step: String, payload: Payload) = Unit\n\n" +
                    "    override fun onError(step: String, error: Exception, payload: Payload) = Unit\n",
            ),
        )
    }
}
