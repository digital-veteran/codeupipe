// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.syntax.Import
import codeupipe.syntax.Range
import codeupipe.syntax.Tokenizer

/**
 * The constants, functions and types that the steps use, as private declarations of the module, and the imports of their
 * files.
 */
class ModuleParts(private val index: SourceIndex) {
    /** Each one after those that it uses. */
    val helpers = ArrayList<String>()
    private val names = HashSet<String>()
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
            if (name in taken || name in names) throw Refusal("`$name` is a name of the module and of an import. Give it another name")
        }
        return found.map(::textOf).distinct().sorted()
    }

    // cup: allow-plain part of LowerStepsFilter
    private fun textOf(one: Import): String =
        "import ${one.path}" + if (one.name == one.path.substringAfterLast('.')) "" else " as ${one.name}"

    fun isHelper(name: String): Boolean = name in names

    /**
     * Looks at a name in code of the module: a declaration of the files goes into the module too. It gives the tokens that
     * go away, such as "shop.steps." before a name of the files.
     */
    // cup: allow-plain part of LowerStepsFilter
    fun look(file: SourceFile, i: Int): Range? {
        val code = file.code
        val member = code.at(i - 1).at(".", "?.") && !index.isAfterPackage(file, i)
        val name = code.at(i).text
        if (member) {
            // A type of the files can have an extension: "price.cents()".
            help(file, i, name, index.units(name).filter { it.isExtension })
            return null
        }
        val packageName = index.packageAt(file, i)
        if (!packageName.isEmpty) return packageName
        val from = file.declarations.imports.firstOrNull { it.name == name }
        val units = index.units(name).filter { !it.isExtension }
        val ours = from?.path?.startsWith("codeupipe.") == true || (name == "codeupipe" && code.at(i + 1).at(".")) ||
            (from == null && units.isEmpty() && file.declarations.imports.any { it.path == "codeupipe.*" } && name in OURS)
        if (ours) {
            val shown = if (name == "codeupipe") code.at(i + 2).text else name
            throw Refusal(
                file,
                i,
                if (shown == "Payload") "the Payload is given to other code. Use it in the steps only" else "`$shown` of codeupipe is not in plain code",
            )
        }
        if (from != null && !index.has(from.path)) return null
        if (from != null && units.isEmpty()) throw Refusal(file, i, "an import of the files with another name is not compiled")
        // "f(rate = 1.0)" and "{ rate -> }" have names of their own.
        if (!code.at(i + 1).at("->") && !(code.at(i + 1).at("=") && code.at(i - 1).at("(", ","))) help(file, i, name, units)
        return null
    }

    // cup: allow-plain part of LowerStepsFilter
    private fun help(file: SourceFile, i: Int, name: String, units: List<SourceIndex.Unit>) {
        if (units.isEmpty()) return
        if (name in TAKEN || name.startsWith("cup")) {
            throw Refusal(file, i, "`$name` is a name of the module too. Give it another name")
        }
        if (!names.add(name)) return
        for (unit in units) {
            if (unit.role != null) throw Refusal(file, i, "a step that uses another step is not compiled. Nest a pipeline")
            if (unit.isVariable) throw Refusal(file, i, "`$name` is a variable of the program. Use a constant")
            if (unit.file != units[0].file) throw Refusal(file, i, "`$name` is declared in two files")
            use(unit.file)
            helpers.add(declaration(unit))
        }
    }

    // cup: allow-plain part of LowerStepsFilter
    private fun declaration(unit: SourceIndex.Unit): String {
        val rewrite = Rewrite(unit.file, unit.all)
        makePrivate(rewrite, unit.file, unit.all.first, unit.nameAt)
        for (i in unit.all.indices) {
            if (unit.file.code.at(i).isWord && !rewrite.has(i) && i != unit.nameAt) look(unit.file, i)?.let { rewrite.drop(it) }
        }
        return rewrite.text()
    }

    /** The code of an argument of a step, with the constants that it uses. */
    // cup: allow-plain part of LowerStepsFilter
    fun argument(use: StepUse, code: String): String {
        val source = Tokenizer.read("(an argument)", code)
        val file = SourceFile(source)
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
