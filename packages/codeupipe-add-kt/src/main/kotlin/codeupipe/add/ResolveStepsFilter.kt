// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf

/**
 * Gives the calls of each pipeline of a layout: a name in steps or hooks is a component of the file, by its name or its
 * class name. A pipeline that has itself as a step is refused.
 *
 * Reads components. Writes calls of each component.
 */
class ResolveStepsFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        val given = payload.components
        payload.components = given.map { it.copy(calls = callsOf(it, given)) }
        val done = HashSet<String>()
        for (component in payload.components) refuseALoop(component, payload.components, emptyList(), done)
    }

    private fun find(name: String, all: List<Component>, of: Component): Component =
        all.firstOrNull { it.name == name || it.typeName == name }
            ?: throw Refusal("$name, a step of ${of.name}, is not a component of the layout.")

    private fun callsOf(component: Component, all: List<Component>): List<StepCall> {
        val steps = component.steps.map { step ->
            if (step.name == null) valve(component, step, all) else step(component, find(step.name, all, component))
        }
        val hooks = component.hooks.map { name ->
            val hook = find(name, all, component)
            if (hook.kind != "hook") throw Refusal("$name in the hooks of ${component.name} is a ${hook.kind}, not a hook.")
            StepCall("useHook", listOf(hook.typeName))
        }
        return steps + hooks
    }

    private fun step(component: Component, used: Component): StepCall = when (used.kind) {
        "predicate" -> throw Refusal(
            "${used.name} is a predicate. A predicate is not a step: put it in a valve: [${used.name}, Filter].",
        )
        "hook" -> throw Refusal("${used.name} is a hook. A hook is not a step: put it in hooks: of ${component.name}.")
        else -> StepCall("add" + used.kind.replaceFirstChar(Char::uppercaseChar), listOf(used.typeName))
    }

    private fun valve(component: Component, step: LayoutStep, all: List<Component>): StepCall {
        val used = listOf(step.predicate, step.filter).map { find(it, all, component) }
        for ((one, wanted) in used.zip(listOf("predicate", "filter"))) {
            if (one.kind == wanted) continue
            throw Refusal(
                "valve: [${step.predicate}, ${step.filter}] in ${component.name}: a valve is [Predicate, Filter], and " +
                    "${one.name} is a ${one.kind}, not a $wanted.",
            )
        }
        return StepCall("addValve", used.map { it.typeName })
    }

    private fun refuseALoop(component: Component, all: List<Component>, path: List<String>, done: MutableSet<String>) {
        // A pipeline can be a step of many others. One look at it is enough.
        if (component.typeName in done) return
        val now = path + component.typeName
        if (component.typeName in path) {
            val loop = now.drop(now.indexOf(component.typeName)).joinToString(" -> ")
            throw Refusal("A pipeline has itself as a step: $loop.")
        }
        for (call in component.calls.filter { it.method == "addPipeline" }) {
            refuseALoop(find(call.types[0], all, component), all, now, done)
        }
        done.add(component.typeName)
    }
}
