// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Function
import codeupipe.syntax.Range
import codeupipe.syntax.Token
import codeupipe.syntax.Tokenizer
import codeupipe.syntax.Type

/**
 * Writes a step as a class of the module: the same class, on plain data in place of the Payload.
 *
 * The class keeps its members and its code. Only what it does with the Payload changes: payload.get("price") becomes the
 * field, payload.price. Each other use of the Payload is refused, so no use can go by unseen. The rewriter runs two times:
 * the first run finds the types of the keys, the second writes the code.
 */
class StepRewriter(
    private val index: SourceIndex,
    private val keys: Keys,
    private val parts: ModuleParts,
    private val data: String,
    /** The pipeline waits, so an Observer can wait too. */
    private val waits: Boolean,
) {
    private lateinit var file: SourceFile
    private lateinit var type: Type
    private lateinit var method: Function
    private lateinit var rewrite: Rewrite
    private var settings: Map<String, String> = emptyMap()
    private val payloads = HashSet<String>()

    // The names that the method declares.
    private var locals: Set<String> = emptySet()
    private val companion get() = type.types.filter { "companion" in it.modifiers }

    private fun at(i: Int): Token = file.code.at(i)

    private fun refuse(token: Int, message: String): Nothing = throw Refusal(file, token, message)

    // cup: allow-plain used by the Filters that type the keys and write the steps
    fun rewrite(use: StepUse, name: String): String {
        file = use.file
        type = use.type
        rewrite = Rewrite(file, type.all)
        parts.use(file)
        val clause = type.supertypeClause
        if (type.supertypes.size != 1 || (clause.first until clause.last).any { at(it).at("by") }) {
            refuse(clause.first, "a step with another supertype is not compiled")
        }
        if (type.constructors.isNotEmpty()) refuse(type.constructors[0].nameAt, "a step with two constructors is not compiled")
        if (type.modifiers.any { it == "abstract" || it == "sealed" || it == "inner" }) {
            refuse(type.nameAt, "a step that is abstract is not compiled")
        }
        val hook = Regex("(Async)?Hook").matches(type.supertypes[0].name)
        noState(type)
        settings = settingsOf(use)
        ModuleParts.makePrivate(rewrite, file, type.all.first, type.nameAt)
        // " : Filter"
        rewrite.put(Range(clause.first, clause.last), if (hook) ": Observer" else "")
        for (function in type.functions) method(function, hook)
        names(name)
        return rewrite.text().replace(Regex(" +\\{"), " {")
    }

    // A step keeps nothing between runs.
    private fun noState(of: Type) {
        of.parameters.firstOrNull { "var" in it.modifiers }?.let { refuse(it.nameAt, NO_STATE) }
        of.variables.firstOrNull { "var" in it.modifiers || SourceIndex.keepsState(file, it.value) }?.let { refuse(it.nameAt, NO_STATE) }
        of.types.filter { it.keyword == "object" }.forEach(::noState)
    }

    // The settings of a step that are text: the members that a key can be.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun settingsOf(use: StepUse): Map<String, String> {
        val given = HashMap<String, String>()
        val names = type.parameters.map { it.name }
        val set = HashSet<String>()
        for ((i, code) in use.arguments.withIndex()) {
            val argument = SourceFile(Tokenizer.read("(an argument)", code), use.madeIn)
            val named = argument.code.at(1).at("=")
            val many = type.parameters.lastOrNull()?.takeIf { "vararg" in it.modifiers }?.name
            val name = if (named) argument.code.at(0).text else names.getOrNull(i) ?: many
            if (name !in names) throw Refusal(use.madeIn, use.madeAt, "`${type.name}` does not take these settings")
            set.add(name!!)
            val value = Range(if (named) 2 else 0, argument.code.tokens.size - 1)
            if (name != many) index.textIn(argument, inside(argument, value))?.let { given[name] = it }
        }
        val left = type.parameters.filter { it.name !in set && "vararg" !in it.modifiers }
        if (left.any { it.value.isEmpty }) throw Refusal(use.madeIn, use.madeAt, "`${type.name}` does not take these settings")
        for (parameter in left) textOf(parameter.value, given, names)?.let { given[parameter.name] = it }
        val found = type.parameters.filter { it.property && it.name in given }.associateTo(HashMap()) { it.name to given.getValue(it.name) }
        val own = names + (type.variables + companion.flatMap { it.variables }).map { it.name }
        // A member hides one of the companion with its name.
        for (variable in (companion.flatMap { it.variables } + type.variables)) {
            val text = if (variable.isConstant) textOf(variable.value, found + given, own) else null
            if (text == null) found.remove(variable.name) else found[variable.name] = text
        }
        return found
    }

    // The text of a value in the class: own are the names that hide those of the files.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun textOf(value: Range, known: Map<String, String>, own: List<String>): String? {
        val name = if (value.isEmpty) "" else at(value.first).text
        return if (name in own) known[name].takeIf { value.size == 1 } else index.textIn(file, value)
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun inside(argument: SourceFile, range: Range): Range =
        if (argument.code.at(range.first).at("(") && argument.code.after(range.first) == range.last) {
            Range(range.first + 1, range.last - 1)
        } else {
            range
        }

    private fun isPayload(type: Range): Boolean = file.code.code(type) in listOf("Payload", "codeupipe.Payload")

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun method(function: Function, hook: Boolean) {
        method = function
        payloads.clear()
        locals = file.localNames(function.all) - function.name
        if (function.receiver.indices.any { at(it).at("Payload") }) {
            refuse(function.nameAt, "an extension of the Payload is not compiled. Give the Payload as a parameter")
        }
        for (parameter in function.parameters.filter { isPayload(it.type) }) {
            rewrite.put(parameter.type, data)
            payloads.add(parameter.name)
        }
        val start = function.nameAt - 1
        val override = (function.all.first until start).firstOrNull { at(it).at("override") }
        val step = payloads.isNotEmpty() && override != null
        if (step && hook && waits && "suspend" !in function.modifiers) rewrite.before(start, "suspend ")
        if (step && !hook) rewrite.drop(Range(override!!, override + 1))
        val body = function.body ?: refuse(function.nameAt, "`${function.name}` has no body")
        var i = body.first
        while (i < body.last) i = rewriteAt(i, body)
    }

    // Rewrites what starts at the token, and gives the index of the next token to look at.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun rewriteAt(i: Int, body: Range): Int {
        val payload = at(i).text
        if (!at(i).isWord || payload !in payloads || at(i - 1).at(".", "?.", "::")) return i + 1
        val other = at(i - 1).at("val", "var", "fun") || at(i + 1).at("->", ":", "=", "in") || (enclosing(i, body)?.let { at(it).at("{") } == true && at(i + 1).at(","))
        if (other) refuse(i, "`$payload` is the name of the Payload and of another value. Give the other one a name of its own")
        if (!at(i + 1).at(".") || !at(i + 3).at("(")) {
            if (givenToMethod(i, body)) return i + 1
            refuse(i, "the Payload is given to other code. Use only get, has, insert, remove, merge, copy and toDict")
        }
        val name = at(i + 2).text
        val close = file.code.pair(i + 3)
        val given = file.scanner.split(Range(i + 4, close))
        if (given.any { at(it.first + 1).at("=") }) refuse(i + 2, "give the arguments of `$name` by their place, not by name")
        return when {
            name == "get" && given.size in 1..2 -> get(payload, i, given, close)
            name == "has" && given.size == 1 -> {
                val key = key(given[0])
                val differs = if (key.isTyped) "!=" else "!=="
                rewrite.put(Range(i, close + 1), "($payload.${key.field} $differs ${key.absent})")
                close + 1
            }
            name == "toDict" && given.isEmpty() -> {
                rewrite.put(Range(i, close + 1), "cupToDict($payload)")
                close + 1
            }
            name == "copy" && given.isEmpty() -> copy(i, close)
            name !in WRITES -> refuse(
                i + 2,
                "`$name` of the Payload is not in plain data. Use only get, has, insert, remove, merge, copy and toDict",
            )
            !isStatement(i, close) -> refuse(i, "write one key in each statement, not in a chain or in an expression")
            name == "remove" && given.size == 1 -> {
                val key = key(given[0])
                rewrite.put(Range(i, close + 1), "$payload.${key.field} = ${key.absent}")
                close + 1
            }
            name == "insert" && given.size == 2 -> {
                write(given[0], given[1], Range(i, given[1].first), "$payload.", Range(given[1].last, close + 1))
                given[1].first
            }
            name == "merge" && given.size == 1 -> merge(payload, i, given[0], close, body)
            else -> refuse(i, "the arguments of `$name` are not those of the Payload")
        }
    }

    private fun isStatement(i: Int, close: Int): Boolean {
        val before = at(i - 1)
        val starts = before.at("{", "}", ";", ")", "else", "->") || (file.code.startsLine(i) && !before.at("(", ",", "=", "?:"))
        val after = at(close + 1)
        val ends = after.at("}", ";", "else") || (file.code.startsLine(close + 1) && !after.at(".", "?.", "?:", "as", "as?"))
        return starts && ends
    }

    // The index of the bracket around a token.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun enclosing(token: Int, body: Range): Int? {
        var i = token - 1
        while (i >= body.first) {
            if (at(i).at("(", "{", "[", "\${")) return i
            i = if (at(i).at(")", "}", "]")) file.code.pair(i) - 1 else i - 1
        }
        return null
    }

    // A method of the class that takes a Payload takes the plain data.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun givenToMethod(i: Int, body: Range): Boolean {
        val alone = at(i - 1).at("(", ",") && at(i + 1).at(")", ",")
        val open = enclosing(i, body)
        if (!alone || open == null || !at(open).at("(")) return false
        return type.functions.any { at(open - 1).at(it.name) && it.parameters.any { one -> isPayload(one.type) } }
    }

    private fun key(range: Range): Key {
        val name = textOf(at(range.first))?.takeIf { range.size == 1 }
            ?: settings[at(range.last - 1).text]?.takeIf { (range.size == 1 && at(range.first).text !in locals) || (range.size == 3 && at(range.first).at("this")) }
            ?: index.textIn(file, range)?.takeIf { !isLocal(at(range.first).text) }
            ?: refuse(range.first, "the key is not text in the code. Write the key, or give it to the step as a setting")
        return keys.at(name)
    }

    // A parameter, a member or a local value hides a constant with its name.
    private fun isLocal(name: String): Boolean = name in locals || type.parameters.any { it.name == name } ||
        (listOf(type) + companion).any { one -> one.variables.any { it.name == name } }

    private fun shown(range: Range): Shown? = InferKind(file, type, method, index).of(range)

    // payload.get("price") as? Double, payload.get("price") as Double, payload.get("price", 0.0) as Double
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun get(payload: String, i: Int, given: List<Range>, close: Int): Int {
        val key = key(given[0])
        val field = "$payload.${key.field}"
        val cast = at(close + 1).text.takeIf { at(close + 1).at("as", "as?") }
        val kind = KeyKind.entries.firstOrNull { cast != null && at(close + 2).at(it.type) && it != KeyKind.ANY && !at(close + 3).at(".", "<") }
        val nullable = at(close + 3).at("?")
        val fallback = given.getOrNull(1)
        val typed = kind != null && (fallback == null || (cast == "as" && !nullable && shown(fallback) == Shown(kind)))
        // "payload.get("price") == null" asks only if there is a value.
        val asks = fallback == null && at(close + 1).at("==", "!=") && at(close + 2).at("null")
        if (asks && key.isTyped) {
            rewrite.put(Range(i, close + 1), field)
            return close + 1
        }
        if (!asks) key.seen.add(if (typed) kind!! else KeyKind.ANY)
        if (typed && key.isTyped) {
            val end = close + if (nullable) 4 else 3
            when {
                fallback != null -> {
                    rewrite.putUpTo(i, fallback.first, "($field ?: ")
                    rewrite.put(Range(fallback.last, end), ")")
                    return fallback.first
                }
                // "as Double" of an absent key fails, as in the pipeline.
                cast == "as" && !nullable -> rewrite.put(Range(i, close + 1), field)
                else -> rewrite.put(Range(i, end), field)
            }
            return end
        }
        if (fallback != null) {
            rewrite.putUpTo(i, fallback.first, "cupGet($field, ")
            rewrite.put(Range(fallback.last, close + 1), ")")
            return fallback.first
        }
        rewrite.put(Range(i, close + 1), "cupGet($field)")
        return close + 1
    }

    // "payload.price = value": before is all that comes before the value, and after all that comes after it.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun write(name: Range, value: Range, before: Range, target: String, after: Range, end: String = "") {
        val key = key(name)
        val shown = shown(value)
        key.seen.add(shown?.kind ?: KeyKind.ANY)
        val literal = value.size == 1 && at(value.first).text.all { it.isDigit() }
        val lines = (value.first + 1 until value.last).any { file.code.startsLine(it) }
        val (open, close) = when {
            !key.isTyped -> "cupValue(" to ")"
            shown?.whole == true && literal -> "" to ".0"
            shown?.whole == true -> (if (value.size == 1) "" to ".toDouble()" else "(" to ").toDouble()")
            // In brackets, a new line does not end the value.
            lines -> "(" to ")"
            else -> "" to ""
        }
        rewrite.putUpTo(before.first, before.last, "$target${key.field} = $open")
        rewrite.putAfter(value.last - 1, after, close + end)
    }

    // val draft = payload.copy()
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun copy(i: Int, close: Int): Int {
        val typed = at(i - 1).at("=") && isPayload(Range(i - 2, i - 1)) && at(i - 3).at(":")
        val name = if (typed) i - 4 else i - 2
        val kept = at(i - 1).at("=") && at(name).isWord && at(name - 1).at("val", "var")
        if (!kept || !(file.code.startsLine(close + 1) || at(close + 1).at(";", "}"))) {
            refuse(i, "a copy of the Payload is kept in a name: val draft = payload.copy()")
        }
        if (typed) rewrite.put(Range(i - 2, i - 1), data)
        payloads.add(at(name).text)
        return close + 1
    }

    // merge(draft), merge(Payload("a" to 1, "b" to 2)), merge(Payload(mapOf("a" to 1)))
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun merge(payload: String, i: Int, given: Range, close: Int, body: Range): Int {
        if (given.size == 1 && at(given.first).text in payloads) {
            rewrite.put(Range(i, close + 1), "cupMerge($payload, ${at(given.first).text})")
            return close + 1
        }
        var first = if (at(given.first).at("codeupipe")) given.first + 2 else given.first
        val made = at(first).at("Payload") && at(first + 1).at("(") && file.code.after(first + 1) == given.last
        if (!made) {
            refuse(given.first, "a merge of a Payload that this step did not make is not compiled. Merge a copy, or Payload(\"key\" to value)")
        }
        first += 2
        var entries = Range(first, given.last - 1)
        if (at(first).at("mapOf") && at(first + 1).at("(") && file.code.after(first + 1) == entries.last) {
            entries = Range(first + 2, entries.last - 1)
        }
        val seen = HashSet<String>()
        val pairs = file.scanner.split(entries).map { entry ->
            val to = entry.indices.firstOrNull { at(it).at("to") && enclosing(it, entry) == null }
            if (to == null) refuse(entry.first, "write each entry of the merge as \"key\" to value")
            if (!seen.add(key(Range(entry.first, to)).name)) refuse(entry.first, "the key is two times in one merge. Keep one")
            Range(entry.first, to) to Range(to + 1, entry.last)
        }
        if (pairs.isEmpty()) {
            rewrite.put(Range(i, close + 1), "cupMerge($payload, $data())")
            return close + 1
        }
        var from = i
        for ((n, pair) in pairs.withIndex()) {
            val end = if (n + 1 == pairs.size) close + 1 else pairs[n + 1].first.first
            val target = if (n == 0) "cupMerge($payload, $data(" else ""
            write(pair.first, pair.second, Range(from, pair.second.first), target, Range(pair.second.last, end), if (n + 1 == pairs.size) "))" else ",")
            from = end
        }
        // The values are rewritten too: they can read the Payload.
        for ((_, value) in pairs) {
            var at = value.first
            while (at < value.last) at = rewriteAt(at, body)
        }
        return close + 1
    }

    // The other names of the class: its own, and those of the files.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    private fun names(name: String) {
        val own = (type.parameters.map { it.name } + type.variables.map { it.name } + type.functions.map { it.name } + type.types.map { it.name }).toSet()
        val inside = file.localNames(type.all)
        for (i in type.all.indices) {
            if (!at(i).isWord || rewrite.has(i)) continue
            when {
                at(i).at(type.name) && !at(i - 1).at(".", "?.") -> if (name != type.name) rewrite.put(Range(i, i + 1), name)
                at(i).text in own || (at(i).text in payloads) -> Unit
                else -> parts.look(file, i, inside)?.let { rewrite.drop(it) }
            }
        }
    }

    private companion object {
        const val NO_STATE = "a step does not change its settings. Keep what a run changes in the Payload"
        val WRITES = setOf("insert", "remove", "merge")
    }
}
