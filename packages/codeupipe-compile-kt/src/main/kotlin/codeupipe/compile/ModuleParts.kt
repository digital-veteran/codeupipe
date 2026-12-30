// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Import
import codeupipe.syntax.Range
import codeupipe.syntax.Scanner
import codeupipe.syntax.Tokenizer

/**
 * The constants, functions and types that the steps use, as private declarations of the module, and the imports of their
 * files.
 */
class ModuleParts(private val index: SourceIndex) {
    /** Each one after those that it uses. */
    val helpers = ArrayList<String>()
    /** Each name that the files gave to the module, with its file. That of an extension starts with ".". */
    private val names = HashMap<String, SourceFile>()
    private val taken = HashSet<Pair<SourceFile, Int>>()

    /** Each name that is not one of the files, where it is seen. That of a member starts with ".". */
    private val outside = HashMap<String, Pair<SourceFile, Int>>()
    private val files = LinkedHashSet<SourceFile>()

    /** The file has code in the module, so its imports are in it too. */
    fun use(file: SourceFile) {
        files.add(file)
    }

    /** The imports of the module, in the order of their names. */
    // cup: allow-plain part of LowerStepsFilter
    fun imports(taken: Set<String>): List<String> {
        val found = files.flatMap { it.declarations.imports }
            .filter { !it.path.startsWith("codeupipe.") && !index.has(it.path) }
        val named = found.filter { it.name != "*" }.groupBy { it.name }
        for ((name, all) in named) {
            if (all.any { it.path != all[0].path }) throw Refusal("`$name` is imported from two packages. Give one another name")
            // The same class as the one that the module uses.
            val same = name in STANDARD && (all[0].path.startsWith("kotlin.") || all[0].path.startsWith("java.util."))
            if ((name in taken && !same) || name in names) throw Refusal("`$name` is a name of the module and of an import. Give it another name")
        }
        return found.map(::textOf).distinct().sorted()
    }

    // cup: allow-plain part of LowerStepsFilter
    private fun textOf(one: Import): String =
        "import ${one.path}" + if (one.name == one.path.substringAfterLast('.')) "" else " as ${one.name}"

    fun isHelper(name: String): Boolean = name in names

    /**
     * Looks at a name in code of the module: a declaration of the files goes into the module too. It gives the tokens that
     * go away, such as "shop.steps." before a name of the files. own: the names that the code around it declares.
     */
    // cup: allow-plain part of LowerStepsFilter
    fun look(file: SourceFile, i: Int, own: Set<String> = emptySet()): Range? {
        val code = file.code
        val written = index.packageBefore(file, i)
        val name = code.at(i).text
        if (code.at(i - 1).at(".", "?.") && written == null) {
            // A type of the files can have an extension: "price.cents()".
            val extensions = index.units(name, file).filter { it.isExtension }
            if (extensions.isEmpty()) outside.putIfAbsent(".$name", file to i)
            help(file, i, name, extensions)
            return null
        }
        val packageName = index.packageAt(file, i)
        if (!packageName.isEmpty) return packageName
        val imports = file.home.declarations.imports
        val from = imports.firstOrNull { it.name == name }.takeIf { written == null }
        val units = index.units(name, file, written).filter { !it.isExtension }
        val ours = from?.path?.startsWith("codeupipe.") == true || (name == "codeupipe" && code.at(i + 1).at(".")) ||
            (from == null && units.isEmpty() && imports.any { it.path == "codeupipe.*" } && name in OURS)
        if (ours) {
            val shown = if (name == "codeupipe") code.at(i + 2).text else name
            throw Refusal(
                file,
                i,
                if (shown == "Payload") "the Payload is given to other code. Use it in the steps only" else "`$shown` of codeupipe is not in plain code",
            )
        }
        if (from != null && !index.has(from.path)) return null.also { outside.putIfAbsent(name, file to i) }
        if (from != null && units.isEmpty()) throw Refusal(file, i, "an import of the files with another name is not compiled")
        // "f(rate = 1.0)" and "{ rate -> }" have names of their own. "when (rate) { LOW -> }" has not.
        val argument = code.at(i + 1).at("=") && code.at(i - 1).at("(", ",")
        val parameter = code.at(i + 1).at("->") && code.at(i - 1).at("{") && units.any { it.isVariable || it.role != null }
        if (units.isEmpty() && !argument && name !in Scanner.MODIFIERS && name !in SOFT && name !in own) outside.putIfAbsent(name, file to i)
        if (!argument && !parameter) help(file, i, name, units)
        return null
    }

    // cup: allow-plain part of LowerStepsFilter
    private fun help(file: SourceFile, i: Int, name: String, units: List<SourceIndex.Unit>) {
        if (units.isEmpty()) return
        if (name in TAKEN || name in STANDARD || name.startsWith("cup")) {
            throw Refusal(file, i, "`$name` is a name of the module too. Give it another name")
        }
        for (unit in units) {
            if (!taken.add(unit.file to unit.all.first)) continue
            if (unit.role != null) throw Refusal(file, i, "a step that uses another step is not compiled. Nest a pipeline")
            if (unit.isVariable) throw Refusal(file, i, "`$name` is a variable of the program. Use a constant")
            val known = (if (unit.isExtension) ".$name" else name)
            if (names.getOrPut(known) { unit.file } != unit.file) throw Refusal(file, i, "`$name` is declared in two files")
            use(unit.file)
            helpers.add(declaration(unit))
        }
    }

    // cup: allow-plain part of LowerStepsFilter
    private fun declaration(unit: SourceIndex.Unit): String {
        val rewrite = Rewrite(unit.file, unit.all)
        makePrivate(rewrite, unit.file, unit.all.first, unit.nameAt)
        val own = unit.file.localNames(Range(unit.nameAt + 1, unit.all.last))
        for (i in unit.all.indices) {
            if (unit.file.code.at(i).isWord && !rewrite.has(i) && i != unit.nameAt) look(unit.file, i, own)?.let { rewrite.drop(it) }
        }
        return rewrite.text()
    }

    /**
     * In the module, code of one file sees the names that another file gave to it. A name must not get another meaning by
     * that. names: those of the classes of the steps.
     */
    // cup: allow-plain part of LowerStepsFilter
    fun checkMeanings(steps: Set<String>) {
        for ((name, place) in outside) {
            if (name !in names && name !in steps) continue
            val shown = name.removePrefix(".")
            throw Refusal(place.first, place.second, "`$shown` is another thing in another file of the pipeline. Give one another name")
        }
    }

    /** The code of an argument of a step, with the constants that it uses. */
    // cup: allow-plain part of LowerStepsFilter
    fun argument(use: StepUse, code: String): String {
        val source = Tokenizer.read("(an argument)", code)
        val file = SourceFile(source, use.madeIn)
        val rewrite = Rewrite(file, Range(0, source.tokens.size - 1))
        for (i in 0 until source.tokens.size - 1) {
            if (!source.at(i).isWord || rewrite.has(i)) continue
            // A name of an argument is a name in the file of the pipeline.
            val imported = use.madeIn.declarations.imports.any { it.name == source.at(i).text && !index.has(it.path) }
            if (imported) use(use.madeIn) else look(file, i)?.let { rewrite.drop(it) }
        }
        return rewrite.text()
    }

    companion object {
        /** The names that each module has. */
        val TAKEN = setOf("State", "StepFailure", "Observer", "Absent", "run", "runAsync", "runObserved")

        /** The names of the standard library that the text of a module uses. */
        val STANDARD = setOf(
            "Any", "Boolean", "Double", "String", "Number", "List", "Map", "ArrayList", "HashMap", "LinkedHashMap", "Exception",
            "emptyMap", "emptyList", "listOf", "all", "map", "mapValues", "withIndex", "also", "clear", "add", "remove",
        )

        // Words that are not names in each place.
        private val SOFT = setOf("get", "set", "by", "init", "constructor", "where", "field", "it", "catch", "finally")
        private val OURS = setOf(
            "Payload", "Pipeline", "PipelineOf", "State", "StepFailure", "KeyPredicate", "KeyType", "Filter", "Tap", "Predicate", "Hook",
        )

        /** "internal class X" becomes "private class X". */
        // cup: allow-plain part of LowerStepsFilter
        fun makePrivate(rewrite: Rewrite, file: SourceFile, first: Int, nameAt: Int) {
            var i = first
            while (file.code.at(i).at("@")) i = file.scanner.afterAnnotation(i)
            val shown = (i until nameAt).firstOrNull { file.code.at(it).at("public", "internal", "private") }
            if (shown == null) rewrite.before(i, "private ") else rewrite.put(Range(shown, shown + 1), "private")
        }
    }
}
