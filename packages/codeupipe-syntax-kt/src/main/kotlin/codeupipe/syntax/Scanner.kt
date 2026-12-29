// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.syntax

/**
 * Finds the declarations of a file in its tokens.
 *
 * It is not the parser of Kotlin: it knows the shape of a declaration and where an expression ends, and leaves the code
 * inside to its caller.
 */
class Scanner(private val source: Source) {
    private class Body {
        val types = ArrayList<Type>()
        val functions = ArrayList<Function>()
        val variables = ArrayList<Variable>()
        val aliases = ArrayList<Alias>()
        val initializers = ArrayList<Range>()
        val constructors = ArrayList<Function>()
    }

    private fun at(index: Int): Token = source.at(index)

    // cup: allow-plain a reader of tokens
    fun file(): Declarations {
        var i = 0
        val last = source.tokens.size - 1
        while (at(i).at("@") && at(i + 1).at("file")) i = afterAnnotation(i)
        var packageName = ""
        if (at(i).at("package")) {
            val end = lineEnd(i)
            packageName = source.code(Range(i + 1, end))
            i = end
        }
        val imports = ArrayList<Import>()
        while (at(i).at("import", ";")) {
            val end = if (at(i).at(";")) i + 1 else lineEnd(i)
            if (at(i).at("import")) imports.add(importIn(Range(i + 1, end)))
            i = end
        }
        val body = scan(Range(i, last))
        return Declarations(packageName, imports, body.types, body.functions, body.variables, body.aliases)
    }

    private fun lineEnd(from: Int): Int {
        var i = from + 1
        while (at(i).kind != Kind.END && !source.startsLine(i) && !at(i).at(";")) i++
        return i
    }

    private fun importIn(range: Range): Import {
        val named = range.indices.firstOrNull { at(it).at("as") }
        val path = source.code(Range(range.first, named ?: range.last))
        return Import(path, if (named != null) at(named + 1).text else path.substringAfterLast('.'))
    }

    /** The types that are declared in the code of a function, not those inside of them. */
    // cup: allow-plain a reader of tokens
    fun typesIn(range: Range): List<Type> {
        val found = ArrayList<Type>()
        var i = range.first
        while (i < range.last) {
            val declares = at(i).at("class", "interface") && at(i + 1).isWord && !at(i - 1).at("::", ".")
            if (!declares) {
                i++
                continue
            }
            val type = type(i, i, emptyList(), range.last)
            found.add(type)
            i = type.all.last
        }
        return found
    }

    /** The parts of a range between its commas. Commas inside of brackets do not count. */
    // cup: allow-plain a reader of tokens
    fun split(range: Range): List<Range> {
        val parts = ArrayList<Range>()
        var start = range.first
        var i = range.first
        while (i < range.last) {
            when {
                at(i).at(",") -> {
                    parts.add(Range(start, i))
                    start = ++i
                }
                at(i).at("<") -> i = afterAngles(i).coerceAtLeast(i + 1)
                else -> i = source.after(i)
            }
        }
        if (start < range.last) parts.add(Range(start, range.last))
        return parts
    }

    /** The index after the type arguments that start at "<", or the same index when they are not type arguments. */
    // cup: allow-plain a reader of tokens
    fun afterAngles(from: Int): Int {
        if (!at(from).at("<")) return from
        var depth = 0
        var i = from
        while (true) {
            val token = at(i)
            when {
                token.at("<") -> depth++
                token.at(">") -> if (--depth == 0) return i + 1
                token.at("(") -> i = source.pair(i)
                token.isWord || token.at(".", ",", "?", "*", ":", "->", "@") -> Unit
                else -> return from
            }
            i++
        }
    }

    /** The index after the expression that starts at from. A new line ends it, unless the code goes on. */
    // cup: allow-plain a reader of tokens
    fun afterExpression(from: Int, limit: Int): Int {
        var i = from
        while (i < limit) {
            if (at(i).at(";", ",", ")", "]", "}")) return i
            if (i > from && source.startsLine(i) && !goesOn(i)) return i
            i = source.after(i)
        }
        return limit
    }

    // The line before does not end here, or the line that starts here is a part of it.
    // cup: allow-plain a reader of tokens
    private fun goesOn(i: Int): Boolean {
        val next = at(i)
        val before = at(i - 1)
        if (next.at(".", "?.", "?:", "&&", "||", "as", "as?", "else", "::", "->")) return true
        if (before.kind == Kind.SYMBOL) return !before.at(")", "]", "}", "!!", "++", "--", ">", "*", "?")
        if (before.at("else", "in", "is", "as", "as?", "return", "throw", "to", "and", "or", "by")) return true
        // if (..) and while (..) take the next line.
        return false
    }

    // The index after "@Name(..)", "@file:Name" or "@[A B]".
    // cup: allow-plain a reader of tokens
    private fun afterAnnotation(from: Int): Int {
        var i = from + 1
        if (at(i).at("[")) return source.after(i)
        while (at(i + 1).at(".", ":")) i += 2
        i++
        if (at(i).at("<")) i = afterAngles(i)
        if (at(i).at("(") && at(i).offset == at(i - 1).end) i = source.after(i)
        return i
    }

    // cup: allow-plain a reader of tokens
    private fun scan(range: Range): Body {
        val body = Body()
        var i = range.first
        while (i < range.last) {
            val start = i
            val modifiers = ArrayList<String>()
            while (at(i).at("@") || (at(i).text in MODIFIERS && !at(i + 1).at("(", "=", ":", "."))) {
                if (at(i).at("@")) {
                    i = afterAnnotation(i)
                } else {
                    modifiers.add(at(i).text)
                    i++
                }
            }
            i = declaration(start, i, modifiers, range.last, body)
        }
        return body
    }

    // cup: allow-plain a reader of tokens
    private fun declaration(start: Int, i: Int, modifiers: List<String>, limit: Int, body: Body): Int {
        val token = at(i)
        when {
            token.at("fun") && at(i + 1).at("interface") ->
                return type(start, i + 1, modifiers, limit).also(body.types::add).all.last
            token.at("class", "interface", "object") ->
                return type(start, i, modifiers, limit).also(body.types::add).all.last
            token.at("fun") -> return function(start, i, modifiers, limit).also(body.functions::add).all.last
            token.at("val", "var") -> return variable(start, i, modifiers, limit).also(body.variables::add).all.last
            token.at("typealias") -> {
                val end = afterExpression(i, limit)
                body.aliases.add(Alias(at(i + 1).text, Range(start, end)))
                return end
            }
            token.at("init") && at(i + 1).at("{") -> {
                body.initializers.add(Range(i + 2, source.pair(i + 1)))
                return source.after(i + 1)
            }
            token.at("constructor") -> return constructor(start, i, modifiers).also(body.constructors::add).all.last
            else -> return source.after(i)
        }
    }

    // cup: allow-plain a reader of tokens
    private fun parameters(open: Int): List<Parameter> = split(Range(open + 1, source.pair(open))).mapNotNull { part ->
        var i = part.first
        val modifiers = ArrayList<String>()
        while (i < part.last && !at(i + 1).at(":")) {
            if (at(i).at("@")) {
                i = afterAnnotation(i)
            } else {
                modifiers.add(at(i++).text)
            }
        }
        if (i >= part.last) return@mapNotNull null
        val equals = (i until part.last).firstOrNull { at(it).at("=") } ?: part.last
        Parameter(at(i).text, i, Range(i + 2, equals), Range(minOf(equals + 1, part.last), part.last), modifiers)
    }

    // The index after a type: "Map<String, Any?>", "(Payload) -> Unit", "suspend () -> T".
    // cup: allow-plain a reader of tokens
    private fun afterType(from: Int, limit: Int): Int {
        var i = from
        while (i < limit) {
            when {
                at(i).at("(") -> i = source.after(i)
                at(i).at("<") -> i = afterAngles(i).coerceAtLeast(i + 1)
                at(i).at(".", "?", "->", "&") -> i++
                at(i).at("@") -> i = afterAnnotation(i)
                at(i).isWord && (i == from || at(i - 1).at(".", "->", "&", "suspend")) -> i++
                else -> return i
            }
        }
        return i
    }

    // cup: allow-plain a reader of tokens
    private fun function(start: Int, keyword: Int, modifiers: List<String>, limit: Int): Function {
        var i = keyword + 1
        if (at(i).at("<")) i = afterAngles(i)
        // The name is the last word before the "(": "fun Map<String, Any?>.price(..)".
        var name = i
        while (!at(name + 1).at("(") && name < limit) name = if (at(name).at("<")) afterAngles(name) else name + 1
        if (at(i).at("(") && !at(name).isWord) name = i
        val receiver = if (name > i) Range(i, name - 1) else Range(i, i)
        val open = name + 1
        if (!at(open).at("(")) return Function(at(i).text, i, Range(start, limit), modifiers, receiver, emptyList(), Range(i, i), null, false)
        i = source.after(open)
        var result = Range(i, i)
        if (at(i).at(":")) {
            result = Range(i + 1, afterType(i + 1, limit))
            i = result.last
        }
        if (at(i).at("where")) while (i < limit && !at(i).at("{", "=")) i++
        var body: Range? = null
        val isExpression = at(i).at("=")
        if (at(i).at("{")) {
            body = Range(i + 1, source.pair(i))
            i = source.after(i)
        } else if (isExpression) {
            body = Range(i + 1, afterExpression(i + 1, limit))
            i = body.last
        }
        return Function(at(name).text, name, Range(start, i), modifiers, receiver, parameters(open), result, body, isExpression)
    }

    // cup: allow-plain a reader of tokens
    private fun constructor(start: Int, keyword: Int, modifiers: List<String>): Function {
        val parameters = parameters(keyword + 1)
        var i = source.after(keyword + 1)
        if (at(i).at(":")) i = source.after(i + 2)
        val body = if (at(i).at("{")) Range(i + 1, source.pair(i)) else null
        if (body != null) i = source.after(i)
        val none = Range(i, i)
        return Function("constructor", keyword, Range(start, i), modifiers, none, parameters, none, body, false)
    }

    // cup: allow-plain a reader of tokens
    private fun variable(start: Int, keyword: Int, modifiers: List<String>, limit: Int): Variable {
        var name = keyword + 1
        if (at(name).at("<")) name = afterAngles(name)
        // An extension: "val Payload.price".
        while (at(name + 1).at(".", "<", "?.")) name = if (at(name + 1).at("<")) afterAngles(name + 1) + 1 else name + 2
        var i = name + 1
        var type = Range(i, i)
        if (at(i).at(":")) {
            type = Range(i + 1, afterType(i + 1, limit))
            i = type.last
        }
        var value = Range(i, i)
        if (at(i).at("=", "by")) {
            value = Range(i + 1, afterExpression(i + 1, limit))
            i = value.last
        }
        val accessors = i
        while (isAccessor(i)) {
            while (at(i).text in MODIFIERS) i++
            i++
            if (!at(i).at("(")) continue
            i = source.after(i)
            if (at(i).at(":")) i = afterType(i + 1, limit)
            i = if (at(i).at("{")) source.after(i) else afterExpression(i + 1, limit)
        }
        return Variable(at(name).text, name, Range(start, i), modifiers + at(keyword).text, type, value, Range(accessors, i))
    }

    private fun isAccessor(from: Int): Boolean {
        var i = from
        while (at(i).text in MODIFIERS) i++
        val named = at(i).at("get", "set")
        return named && (at(i + 1).at("(") || (i > from && source.startsLine(i + 1)))
    }

    // cup: allow-plain a reader of tokens
    private fun type(start: Int, keyword: Int, modifiers: List<String>, limit: Int): Type {
        var i = keyword + 1
        val named = at(i).isWord && !at(i).at("{", ":")
        val nameAt = if (named) i++ else keyword
        val isGeneric = at(i).at("<")
        if (isGeneric) i = afterAngles(i)
        // "class X private constructor(..)", "class X @Inject constructor(..)"
        val before = i
        while (at(i).at("@") || at(i).text in MODIFIERS) i = if (at(i).at("@")) afterAnnotation(i) else i + 1
        if (at(i).at("constructor")) i++ else i = before
        var parameters = emptyList<Parameter>()
        if (at(i).at("(")) {
            parameters = parameters(i)
            i = source.after(i)
        }
        val clause = i
        val supertypes = ArrayList<Supertype>()
        if (at(i).at(":")) {
            do {
                i = supertype(i + 1, limit, supertypes)
            } while (at(i).at(","))
        }
        if (at(i).at("where")) while (i < limit && !at(i).at("{")) i++
        val clauseRange = Range(clause, i)
        val body = if (at(i).at("{")) Range(i + 1, source.pair(i)) else Range(i, i)
        if (at(i).at("{")) i = source.after(i)
        val inside = scan(if ("enum" in modifiers) afterEntries(body) else body)
        val name = if (named) at(nameAt).text else "Companion"
        return Type(
            name, nameAt, at(keyword).text, Range(start, i), modifiers, isGeneric, parameters, supertypes, clauseRange, body,
            inside.functions, inside.variables, inside.types, inside.initializers, inside.constructors,
        )
    }

    // The entries of an enum come first, to a ";".
    private fun afterEntries(body: Range): Range {
        var i = body.first
        while (i < body.last && !at(i).at(";")) i = source.after(i)
        return Range(i, body.last)
    }

    // cup: allow-plain a reader of tokens
    private fun supertype(from: Int, limit: Int, found: MutableList<Supertype>): Int {
        var i = from
        while (at(i).at("@")) i = afterAnnotation(i)
        val first = i
        while (at(i + 1).at(".")) i += 2
        val name = at(i).text
        i++
        if (at(i).at("<")) i = afterAngles(i)
        if (at(i).at("(")) i = source.after(i)
        if (at(i).at("by")) i = afterDelegate(i + 1, limit)
        found.add(Supertype(name, Range(first, i)))
        return i
    }

    private fun afterDelegate(from: Int, limit: Int): Int {
        var i = from
        while (i < limit && !at(i).at(",", "{") && !(i > from && source.startsLine(i))) i = source.after(i)
        return i
    }

    companion object {
        val MODIFIERS = setOf(
            "public", "private", "internal", "protected", "open", "abstract", "final", "sealed", "data", "enum", "annotation",
            "inner", "companion", "override", "suspend", "inline", "noinline", "crossinline", "operator", "infix", "tailrec",
            "external", "const", "lateinit", "expect", "actual", "vararg", "value", "reified",
        )
    }
}
