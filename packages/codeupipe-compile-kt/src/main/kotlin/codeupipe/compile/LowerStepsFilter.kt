// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.FilterOf

/**
 * Writes each step as a class on plain data. Two uses of a step with the same keys share a class.
 *
 * Reads sources, pipeline, plan and keys. Writes declarations and imports, and the lowered code of the plan.
 */
class LowerStepsFilter : FilterOf<CompileRun> {
    override fun call(payload: CompileRun) {
        val index = SourceIndex(payload.sources)
        val parts = ModuleParts(index)
        val rewriter = StepRewriter(index, payload.keys, parts, payload.dataName, payload.plan.waits)
        val names = (ModuleParts.TAKEN + ModuleParts.STANDARD + payload.dataName).toHashSet()
        val written = LinkedHashMap<String, Pair<String, String>>()
        for (use in payload.plan.uses) {
            val type = use.type.name
            val same = rewriter.rewrite(use, type)
            val (name, _) = written.getOrPut(same) {
                val name = if (names.add(type)) type else generateSequence(2) { it + 1 }.map { "${type}_$it" }.first(names::add)
                name to rewriter.rewrite(use, name)
            }
            val arguments = use.arguments.map { parts.argument(use, it) }
            use.lowered = if (use.type.keyword == "object") name else "$name(${arguments.joinToString(", ")})"
        }
        for (ask in payload.plan.asks) ask.lowered = lowered(ask, payload.keys.at(ask.key))
        names.firstOrNull(parts::isHelper)?.let { throw Refusal("`$it` is a name of the module too. Give it another name") }
        parts.checkMeanings(written.values.mapTo(HashSet()) { it.first })
        payload.declarations = parts.helpers + written.values.map { it.second }
        payload.imports = parts.imports(names)
    }

    private fun lowered(ask: KeyAsk, key: Key): String {
        val field = "payload.${key.field}"
        return when {
            key.isTyped -> "$field != null"
            ask.type == "ANY" -> "$field !== Absent"
            ask.type == "NULL" -> "$field == null"
            else -> "$field is ${TYPES.getValue(ask.type)}"
        }
    }

    private companion object {
        val TYPES = mapOf("BOOLEAN" to "Boolean", "NUMBER" to "Double", "STRING" to "String", "LIST" to "List<*>", "MAP" to "Map<*, *>")
    }
}
