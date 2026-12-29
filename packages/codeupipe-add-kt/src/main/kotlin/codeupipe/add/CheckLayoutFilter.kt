// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf

/**
 * Checks the keys of the layout and the shape of each (conformance/ADD.md, "The keys").
 *
 * Reads layout. Writes directory and components.
 */
class CheckLayoutFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        val layout = payload.layout
        knownKeys(layout, listOf("lang", "root", "components"), "the layout")
        if ("lang" !in layout) throw Refusal("The layout has no lang:. For this command it is lang: kotlin.")
        if (layout["lang"] != "kotlin") {
            throw Refusal("The layout is for ${layout["lang"]}, and this is codeupipe add for kotlin.")
        }
        if ("root" in layout) {
            payload.directory = (layout["root"] as? String)?.ifEmpty { null }
                ?: throw Refusal("root: is a directory, such as src/main/kotlin/pricing.")
        }
        val listed = layout["components"] as? List<*>
        if (listed.isNullOrEmpty()) {
            throw Refusal("components: is a list with one component or more, each with kind: and name:.")
        }
        payload.components = listed.map(::component)
    }

    private fun knownKeys(map: Map<*, *>, keys: List<String>, label: String) {
        val unknown = map.keys.filter { it !in keys }
        if (unknown.isEmpty()) return
        throw Refusal("Unknown key ${unknown.joinToString(", ")} in $label. The keys are: ${keys.joinToString(", ")}.")
    }

    private fun component(item: Any?): Component {
        if (item !is Map<*, *>) throw Refusal("A component is a mapping with kind: and name:, not $item.")
        val name = item["name"] as? String
        val label = if (name == null) "component with no name" else "component $name"
        knownKeys(item, listOf("kind", "name", "description", "steps", "hooks"), "the $label")
        val kind = item["kind"] as? String ?: throw Refusal("The $label has no kind:.")
        if (name == null) throw Refusal("The $label has no name:.")
        val description = item["description"]
        if ("description" in item && description !is String) throw Refusal("The description of the $label is not a text.")
        for (key in listOf("steps", "hooks").filter { it in item }) {
            if (kind != "pipeline") throw Refusal("$key: is only for a pipeline, and $name is a $kind.")
            if (item[key] !is List<*>) throw Refusal("The $key of $name are a list of names.")
        }
        return Component(
            kind = kind,
            name = name,
            description = description as? String ?: "",
            steps = (item["steps"] as? List<*>).orEmpty().map { step(it, name) },
            hooks = (item["hooks"] as? List<*>).orEmpty().map {
                it as? String ?: throw Refusal("The hooks of $name are a list of names.")
            },
        )
    }

    private fun step(given: Any?, of: String): LayoutStep {
        if (given is String) return LayoutStep(given)
        val pair = (given as? Map<*, *>)?.takeIf { it.size == 1 }?.get("valve") as? List<*>
        if (pair?.size == 2) {
            val (predicate, filter) = pair
            if (predicate is String && filter is String) return LayoutStep(null, predicate, filter)
        }
        throw Refusal("The step $given of $of cannot be read. A step is a name, or valve: [Predicate, Filter].")
    }
}
