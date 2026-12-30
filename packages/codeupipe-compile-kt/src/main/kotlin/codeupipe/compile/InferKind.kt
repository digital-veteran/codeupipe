// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Function
import codeupipe.syntax.Kind
import codeupipe.syntax.Range
import codeupipe.syntax.Token
import codeupipe.syntax.Type

/** What the shape of an expression shows of its type. whole: it is a number, and not a Double. */
data class Shown(val kind: KeyKind, val whole: Boolean = false, val nullable: Boolean = false)

/**
 * Says which type an expression has, from its shape: a number, a Boolean, a String, or null when the shape does not show it.
 * Null is always safe: the key then keeps a value of any type, as in the Payload.
 */
class InferKind(
    private val file: SourceFile,
    private val type: Type?,
    private val method: Function?,
    private val index: SourceIndex,
    // One expression can name others that name others: the work for one has an end.
    private val work: IntArray = intArrayOf(5_000),
) {
    private val companion = type?.types.orEmpty().filter { "companion" in it.modifiers }
    private val body = method?.body
    private val locals: Set<Int> by lazy { body?.let { file.locals(it) }.orEmpty() }

    private fun at(i: Int): Token = file.code.at(i)

    /** The type of the expression, when it cannot be null. */
    fun of(range: Range): Shown? = infer(range, 0)?.takeIf { !it.nullable }

    // The indexes of the tokens of a range that are not in brackets or in type arguments.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun outside(range: Range): List<Int> {
        val found = ArrayList<Int>()
        var i = range.first
        while (i < range.last) {
            val angles = if (at(i).at("<")) file.scanner.afterAngles(i) else i
            if (angles > i && at(angles).at("(")) {
                i = angles
                continue
            }
            found.add(i)
            i = file.code.after(i)
        }
        return found
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun infer(range: Range, depth: Int): Shown? {
        if (range.isEmpty || depth > 40 || --work[0] < 0) return null
        val first = at(range.first)
        if (first.at("if")) return choice(range, depth)
        val tokens = outside(range)
        if (tokens.any { at(it).at("if", "when", "try", "throw", "return", "object", "fun", "else") }) return null
        val binary = { i: Int -> i > range.first && (at(i - 1).kind != Kind.SYMBOL || at(i - 1).at(")", "]", "}", "!!", "++", "--", "?")) }
        val last = { vararg: Set<String> -> tokens.lastOrNull { at(it).text in vararg && at(it).kind != Kind.STRING && at(it).kind != Kind.TEMPLATE && binary(it) } }
        if (last(QUESTIONS) != null) return Shown(KeyKind.BOOLEAN)
        val elvis = tokens.firstOrNull { at(it).at("?:") }
        if (elvis != null) {
            val left = infer(Range(range.first, elvis), depth + 1) ?: return null
            if (!left.nullable) return left
            val right = infer(Range(elvis + 1, range.last), depth + 1) ?: return null
            return right.takeIf { it.kind == left.kind && it.whole == left.whole }
        }
        // "a to b", "a until b": a function between two values.
        if (tokens.any { it > range.first && at(it).isWord && !at(it).at("as", "as?") && !at(it - 1).at(".", "?.", "::", "as", "as?") && isValueEnd(it - 1) }) return null
        if (tokens.any { at(it).at("..", "..<", "=", "->", "::") }) return null
        val sum = last(setOf("+", "-")) ?: last(setOf("*", "/", "%"))
        if (sum != null) return arithmetic(infer(Range(range.first, sum), depth + 1), at(sum).text, infer(Range(sum + 1, range.last), depth + 1))
        val cast = last(setOf("as", "as?"))
        if (cast != null) return ofType(Range(cast + 1, range.last))?.let { if (at(cast).at("as?")) it.copy(nullable = true) else it }
        if (first.at("!")) return Shown(KeyKind.BOOLEAN)
        if (first.at("-", "+")) return infer(Range(range.first + 1, range.last), depth + 1)
        return value(range, tokens, depth)
    }

    private fun isValueEnd(i: Int): Boolean = at(i).kind != Kind.SYMBOL || at(i).at(")", "]", "}", "!!")

    // "if (a) 1.0 else 2.0"
    private fun choice(range: Range, depth: Int): Shown? {
        val start = file.code.after(range.first + 1)
        val split = outside(Range(start, range.last)).firstOrNull { at(it).at("else") } ?: return null
        val one = infer(Range(start, split), depth + 1)
        val other = infer(Range(split + 1, range.last), depth + 1)
        return one?.takeIf { it == other }
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun arithmetic(left: Shown?, operator: String, right: Shown?): Shown? = when {
        left == null || left.nullable -> null
        left.kind == KeyKind.STRING -> left.takeIf { operator == "+" }
        left.kind != KeyKind.NUMBER || right?.kind != KeyKind.NUMBER || right.nullable -> null
        else -> Shown(KeyKind.NUMBER, left.whole && right.whole)
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun ofType(range: Range): Shown? {
        if (range.isEmpty) return null
        val nullable = at(range.last - 1).at("?")
        val name = file.code.code(if (nullable) Range(range.first, range.last - 1) else range)
        val shown = when (name.removePrefix("kotlin.")) {
            "Double" -> Shown(KeyKind.NUMBER)
            "Int", "Long", "Float", "Short", "Byte" -> Shown(KeyKind.NUMBER, whole = true)
            "Boolean" -> Shown(KeyKind.BOOLEAN)
            "String" -> Shown(KeyKind.STRING)
            else -> return null
        }
        return shown.copy(nullable = nullable)
    }

    // A literal, a name, a call, or a member of one of them.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun value(range: Range, tokens: List<Int>, depth: Int): Shown? {
        if (at(range.last - 1).at("!!")) return infer(Range(range.first, range.last - 1), depth + 1)?.copy(nullable = false)
        val packageName = index.packageAt(file, range.first)
        if (!packageName.isEmpty) return infer(Range(packageName.last, range.last), depth + 1)
        val dot = tokens.lastOrNull { at(it).at(".", "?.") }
        if (dot != null) {
            val shown = member(range, dot, depth) ?: return null
            // "a?.b.c" can be null too.
            return if (tokens.any { at(it).at("?.") }) shown.copy(nullable = true) else shown
        }
        val first = at(range.first)
        val after = file.code.after(range.first)
        if (first.at("(") && after == range.last) return infer(Range(range.first + 1, range.last - 1), depth + 1)
        if (after == range.last && (first.kind == Kind.STRING || first.kind == Kind.TEMPLATE)) return Shown(KeyKind.STRING)
        if (range.size == 1) return if (first.kind == Kind.NUMBER) number(first.text) else name(range.first, depth)
        val call = first.isWord && at(range.first + 1).at("(") && file.code.after(range.first + 1) == range.last
        return if (call) call(first.text, file.scanner.split(Range(range.first + 2, range.last - 1)), depth) else null
    }

    // Kotlin has no Number for "3u".
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun number(text: String): Shown? {
        if (text.contains('u', ignoreCase = true)) return null
        val double = !text.startsWith("0x") && !text.startsWith("0b") && (text.any { it in ".eE" }) && text.last() !in "fF"
        return Shown(KeyKind.NUMBER, whole = !double)
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun member(range: Range, dot: Int, depth: Int): Shown? {
        val name = at(dot + 1).text
        val call = at(dot + 2).at("(") && file.code.after(dot + 2) == range.last
        if (!call && dot + 2 != range.last) return null
        if (at(range.first).at("this") && dot == range.first + 1) {
            return if (call) call(name, emptyList(), depth) else name(dot + 1, depth)
        }
        // A package before the name: "kotlin.math.round(x)".
        if (at(range.first).at("kotlin") && call) return call(name, file.scanner.split(Range(dot + 3, range.last - 1)), depth)
        if (at(range.first).at("Math") && dot == range.first + 1 && call && index.units("Math", file).isEmpty()) {
            val given = file.scanner.split(Range(dot + 3, range.last - 1))
            return if (name == "round") Shown(KeyKind.NUMBER, whole = true) else call(name, given, depth)
        }
        // A type or an extension of the files can have a member with the name of one of the library.
        // A function of an object of the files: "RateService.rateFor(tier)".
        val owner = index.type(at(range.first).text, file)?.takeIf { dot == range.first + 1 && call && it.declared.keyword == "object" }
        if (owner != null) {
            val function = owner.declared.functions.singleOrNull { it.name == name } ?: return null
            return InferKind(owner.file, owner.declared, function, index, work).ofType(function.result)
        }
        if (index.declaresMember(name)) return null
        if (index.units(name, file).isNotEmpty()) return if (call) call(name, emptyList(), depth) else null
        val text = infer(Range(range.first, dot), depth + 1)?.kind == KeyKind.STRING
        return when {
            !call -> if (name == "size" || (name == "length" && text)) Shown(KeyKind.NUMBER, whole = true) else null
            name == "toDouble" || name == "pow" -> Shown(KeyKind.NUMBER)
            name in WHOLE -> Shown(KeyKind.NUMBER, whole = true)
            name == "toString" || name == "joinToString" || (text && name in TEXTS) -> Shown(KeyKind.STRING)
            name in ANSWERS || (name == "has" && at(dot - 1).isWord) -> Shown(KeyKind.BOOLEAN)
            else -> null
        }
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun name(i: Int, depth: Int): Shown? {
        val name = at(i).text
        if (name == "true" || name == "false") return Shown(KeyKind.BOOLEAN)
        val wide = type?.parameters.orEmpty().filter { it.name == name }.map { it.type to it.value } +
            (type?.variables.orEmpty() + companion.flatMap { it.variables }).filter { it.name == name }.map { it.type to it.value }
        if (!at(i - 1).at(".")) {
            val parameter = method?.parameters?.firstOrNull { it.name == name }
            val declared = locals.filter { at(it).at(name) }
            if (declared.isNotEmpty()) {
                // Which one the code means is only clear when there is one.
                val one = declared.size == 1 && at(declared[0] - 1).at("val", "var") && parameter == null && wide.isEmpty()
                return if (one && index.variable(name, file) == null) local(declared[0], body!!, depth) else null
            }
            if (parameter != null) return ofType(parameter.type)
        }
        if (wide.size > 1) return null
        wide.firstOrNull()?.let { (declared, value) ->
            return if (declared.isEmpty) InferKind(file, type, null, index, work).infer(value, depth + 1) else ofType(declared)
        }
        val constant = index.variable(name, file) ?: return null
        val elsewhere = InferKind(constant.file, null, null, index, work)
        val declared = constant.declared
        return if (declared.type.isEmpty) elsewhere.infer(declared.value, depth + 1) else elsewhere.ofType(declared.type)
    }

    // val total: Double = ..
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun local(name: Int, body: Range, depth: Int): Shown? {
        val equals = (name + 1 until body.last).firstOrNull { at(it).at("=") || file.code.startsLine(it) } ?: return null
        if (at(name + 1).at(":")) return ofType(Range(name + 2, equals))
        if (!at(equals).at("=") || equals != name + 1) return null
        return infer(Range(equals + 1, file.scanner.afterExpression(equals + 1, body.last)), depth + 1)
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    private fun call(name: String, given: List<Range>, depth: Int): Shown? {
        // A local function, or a value that is one.
        if (locals.any { at(it).at(name) } || method?.parameters.orEmpty().any { it.name == name }) return null
        val own = (type?.functions.orEmpty() + companion.flatMap { it.functions }).filter { it.name == name }.map { SourceIndex.Found(file, it) }
        val functions = own.ifEmpty { index.functions(name, file) }
        if (functions.isNotEmpty()) {
            val found = functions.singleOrNull() ?: return null
            val there = InferKind(found.file, if (own.isEmpty()) null else type, found.declared, index, work)
            val result = found.declared.result
            if (!result.isEmpty) return there.ofType(result)
            return if (found.declared.isExpression) there.infer(found.declared.body!!, depth + 1) else null
        }
        if (index.type(name, file) != null) return null
        val kinds = given.map { infer(it, depth + 1) }
        return when (name) {
            "round", "floor", "ceil", "sqrt" -> Shown(KeyKind.NUMBER).takeIf { kinds.size == 1 && kinds[0] == it }
            "abs", "max", "min", "maxOf", "minOf" -> kinds.firstOrNull()?.takeIf { one -> kinds.all { it == one } && one.kind == KeyKind.NUMBER }
            else -> null
        }
    }

    private companion object {
        val QUESTIONS = setOf("||", "&&", "==", "!=", "===", "!==", "<", ">", "<=", ">=", "in", "!in", "is", "!is")
        val WHOLE = setOf("toInt", "toLong", "roundToInt", "roundToLong", "count")
        val TEXTS = setOf(
            "lowercase", "uppercase", "trim", "trimStart", "trimEnd", "replace", "substring", "substringBefore", "substringAfter",
            "take", "drop", "takeLast", "dropLast", "padStart", "padEnd", "removePrefix", "removeSuffix", "repeat",
        )
        val ANSWERS = setOf("isEmpty", "isNotEmpty", "isBlank", "isNotBlank", "startsWith", "endsWith", "contains", "equals", "any", "all", "none")
    }
}
