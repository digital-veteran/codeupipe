// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.FilterOf
import codeupipe.syntax.Range
import codeupipe.syntax.roleOf

/**
 * Finds the pipeline and its steps, from the calls in its init block.
 *
 * Reads sources and pipeline. Writes plan.
 */
class ResolvePipelineFilter : FilterOf<CompileRun> {
    override fun call(payload: CompileRun) {
        payload.plan = Reader(SourceIndex(payload.sources)).pipeline(payload.pipeline, null, emptyList())
    }

    /** The class and the arguments of T(..), or the name of an object. */
    private class Made(val type: String, val arguments: List<Range>, val at: Int, val isCall: Boolean)

    private class Reader(private val index: SourceIndex) {
        private var names = HashMap<String, Range>()

        fun pipeline(name: String, usedAt: Pair<SourceFile, Int>?, path: List<String>): PipelinePlan {
            val refuse = { message: String -> if (usedAt == null) Refusal(message) else Refusal(usedAt.first, usedAt.second, message) }
            if (name in path) throw refuse("`$name` is nested in itself")
            val found = (if (usedAt == null) index.type(name) else index.type(name, usedAt.first, index.packageBefore(usedAt.first, usedAt.second)))
                ?: throw refuse("`$name` has no source in the paths. Give the file of the pipeline and of each step")
            val file = found.file
            val type = found.declared
            val role = file.declarations.roleOf(type)
            if (role?.name != "Pipeline") throw Refusal(file, type.nameAt, "`$name` is not a codeupipe Pipeline")
            if (role.ofOwnData) throw Refusal(file, type.nameAt, "only a pipeline that carries a Payload is compiled")
            if (type.parameters.isNotEmpty() || type.constructors.isNotEmpty()) {
                throw Refusal(file, type.nameAt, "a pipeline with settings is not compiled. Write them in its init block")
            }
            type.variables.firstOrNull()?.let {
                throw Refusal(file, it.nameAt, "a pipeline with members is not compiled. Keep the data in the Payload")
            }
            (type.functions.map { it.nameAt } + type.types.map { it.nameAt }).firstOrNull()?.let {
                throw Refusal(file, it, "a pipeline only adds steps, in its init block")
            }
            val steps = ArrayList<PlannedStep>()
            val hooks = ArrayList<StepUse>()
            names = HashMap()
            for (block in type.initializers) {
                var i = block.first
                while (i < block.last) {
                    val end = file.scanner.afterExpression(i, block.last)
                    if (end > i) statement(file, Range(i, end), steps, hooks, path + name)
                    i = if (end == i || file.code.at(end).at(";")) end + 1 else end
                }
            }
            return PipelinePlan(name, steps, hooks)
        }

        private fun statement(file: SourceFile, all: Range, steps: MutableList<PlannedStep>, hooks: MutableList<StepUse>, path: List<String>) {
            val code = file.code
            val refuse = { message: String -> Refusal(file, all.first, message) }
            if (code.at(all.first).at("val")) {
                // val step = DiscountFilter(0.1)
                val equals = all.indices.firstOrNull { code.at(it).at("=") } ?: throw refuse(ONLY_ADDS)
                names[code.at(all.first + 1).text] = Range(equals + 1, all.last)
                return
            }
            val first = if (code.at(all.first).at("this") && code.at(all.first + 1).at(".")) all.first + 2 else all.first
            if (!code.at(first + 1).at("(") || code.after(first + 1) != all.last) throw refuse(ONLY_ADDS)
            val given = file.scanner.split(Range(first + 2, code.pair(first + 1)))
            val method = code.at(first).text
            if (method == "observe") {
                // Timing is a choice of the caller of the module.
                val lineage = given.withIndex().any { (i, one) ->
                    val named = code.at(one.first + 1).at("=")
                    (if (named) code.at(one.first).at("lineage") else i == 1) && !code.at(one.last - 1).at("false")
                }
                if (lineage) throw refuse("lineage is not compiled: plain data has none. Turn it off, or run the pipeline itself")
                return
            }
            val wanted = if (method == "addValve") 2 else 1
            if (method !in METHODS || given.size != wanted) throw refuse(ONLY_ADDS)
            if (given.any { code.at(it.first + 1).at("=") }) throw refuse("give the arguments of $method by their place, not by name")
            val nested = if (method == "addPipeline") nested(file, given[0], path) else null
            when (method) {
                "useHook" -> {
                    if (path.size > 1) throw refuse("a Hook on a nested pipeline is not compiled. Add it to the outer pipeline")
                    hooks.add(step(file, made(file, given[0]), "Hook"))
                    return
                }
                "addValve" -> {
                    val predicate = made(file, given[0])
                    val ask = predicate.type == "KeyPredicate" && index.type("KeyPredicate", file) == null
                    val filter = step(file, made(file, given[1]), "Filter")
                    steps.add(
                        PlannedStep(
                            label(filter.type.name, steps),
                            filter,
                            predicate = if (ask) null else step(file, predicate, "Predicate"),
                            ask = if (ask) ask(file, predicate) else null,
                        ),
                    )
                }
                "addPipeline" -> steps.add(PlannedStep(label(nested!!.name, steps), nested = nested))
                else -> {
                    val use = step(file, made(file, given[0]), method.removePrefix("add"))
                    steps.add(PlannedStep(label(use.type.name, steps), use, isTap = method == "addTap"))
                }
            }
        }

        // The second use of a label is "AddFilter#2".
        private fun label(name: String, before: List<PlannedStep>): String {
            val count = before.count { it.label.substringBefore('#') == name }
            return if (count == 0) name else "$name#${count + 1}"
        }

        private fun nested(file: SourceFile, given: Range, path: List<String>): PipelinePlan {
            val made = made(file, given)
            if (made.type == "Pipeline") {
                throw Refusal(file, made.at, "a plain Pipeline is not compiled as a step. Nest a named pipeline")
            }
            if (made.arguments.isNotEmpty()) throw Refusal(file, made.at, "a pipeline with settings is not compiled")
            val outer = names
            return pipeline(made.type, file to made.at, path).also { names = outer }
        }

        private fun made(file: SourceFile, value: Range, depth: Int = 0): Made {
            val code = file.code
            val wrong = { Refusal(file, value.first, "make each step as T(..), with its settings as literals") }
            if (depth > 8 || value.isEmpty) throw wrong()
            if (value.size == 1) names[code.at(value.first).text]?.let { return made(file, it, depth + 1) }
            var i = value.first
            while (code.at(i).isWord && code.at(i + 1).at(".")) i += 2
            if (!code.at(i).isWord) throw wrong()
            val name = code.at(i).text
            if (i + 1 == value.last && index.type(name, file, index.packageBefore(file, i))?.declared?.keyword == "object") return Made(name, emptyList(), i, false)
            if (!code.at(i + 1).at("(") || code.after(i + 1) != value.last) throw wrong()
            return Made(name, file.scanner.split(Range(i + 2, code.pair(i + 1))), i, true)
        }

        private fun step(file: SourceFile, made: Made, role: String): StepUse {
            val packageName = index.packageBefore(file, made.at)
            val found = index.type(made.type, file, packageName)
            if (found == null) {
                // T() of a function is a step that only a run of the code can know.
                if (index.units(made.type, file, packageName).isNotEmpty()) {
                    throw Refusal(file, made.at, "make each step as T(..), with its settings as literals")
                }
                throw Refusal(file, made.at, "`${made.type}` has no source in the paths. Give the file of each step")
            }
            val type = found.declared
            val of = found.file.declarations.roleOf(type)
            if (of?.name != role) throw Refusal(file, made.at, "`${made.type}` is not a codeupipe $role")
            if (of.ofOwnData) throw Refusal(file, made.at, "only a step for a Payload is compiled")
            if (type.isGeneric) throw Refusal(file, made.at, "a step with type parameters is not compiled")
            return StepUse(found.file, type, made.arguments.map { setting(file, it) }, file, made.at, of.waits)
        }

        // The code of an argument, which can use literals and constants.
        private fun setting(file: SourceFile, range: Range): String {
            val code = file.code
            val named = code.at(range.first + 1).at("=")
            val out = StringBuilder(if (named) "${code.at(range.first).text} = " else "")
            val start = if (named) range.first + 2 else range.first
            for (i in start until range.last) {
                val token = code.at(i)
                if (i > start && token.offset > code.at(i - 1).end) out.append(' ')
                val name = if (token.isWord) names[token.text] else null
                if (name != null) {
                    out.append("(${setting(file, name)})")
                    continue
                }
                val known = !token.isWord || token.text in LITERAL || index.packages.any { token.text in it } || code.at(i - 1).at(".") ||
                    (index.units(token.text, file).isNotEmpty() && !(code.at(i + 1).at("(") && index.type(token.text, file) == null))
                val member = token.at(".") && index.type(code.at(i - 1).text, file) == null && index.packages.none { code.at(i - 1).text in it }
                if (!known || member || token.at("[", "::", "?.", "{", "\${", "->")) {
                    throw Refusal(file, i, "write each setting of a step as a literal, or as a constant of the files")
                }
                out.append(token.text)
            }
            return out.toString()
        }

        private fun ask(file: SourceFile, made: Made): KeyAsk {
            val place = made.arguments.firstOrNull()
            val local = place?.let { names[file.code.at(it.first).text] } ?: place
            val key = local?.let { index.textIn(file, it) }
                ?: throw Refusal(file, made.at, "the key of a KeyPredicate is not text in the code")
            val type = made.arguments.getOrNull(1)?.let { file.code.at(it.last - 1).text } ?: "ANY"
            if (type !in TYPES) throw Refusal(file, made.at, "the type of a KeyPredicate is not a KeyType")
            return KeyAsk(key, type)
        }
    }

    private companion object {
        const val ONLY_ADDS = "the init block of a pipeline only adds steps"
        val METHODS = setOf("addFilter", "addValve", "addTap", "addPipeline", "useHook")
        val TYPES = setOf("ANY", "NULL", "BOOLEAN", "NUMBER", "STRING", "LIST", "MAP")
        val LITERAL = setOf(
            "true", "false", "null", "listOf", "mapOf", "setOf", "emptyList", "emptyMap", "emptySet", "to", "String", "Double",
            "Int", "Long", "Boolean", "Any", "List", "Map",
        )
    }
}
