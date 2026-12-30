// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

// codeupipe-compile writes a codeupipe pipeline as plain Kotlin.
//
//     codeupipe-compile PATH... PIPELINE [--out FILE] [--package NAME]
//
// The paths are the files, or the directories, of the pipeline and its steps. PIPELINE is the class of the pipeline. With no
// --out the code goes to stdout. Exit code: 0 the code is written, 1 the pipeline is refused, 2 the command could not run.
// With 1 or 2 nothing is written.
import java.io.File
import java.io.IOException
import kotlin.system.exitProcess

// cup: allow-plain the entry of the program: it reads the arguments and writes the file
private fun compile(given: Array<String>) {
    var out: String? = null
    var packageName: String? = null
    val rest = ArrayList<String>()
    val left = given.iterator()
    while (left.hasNext()) {
        val arg = left.next()
        val value = { if (left.hasNext()) left.next() else throw IllegalArgumentException("$arg needs a value") }
        when {
            arg == "--out" -> out = value()
            arg == "--package" -> packageName = value()
            arg.startsWith("--") -> throw IllegalArgumentException("unknown option $arg")
            else -> rest.add(arg)
        }
    }
    require(rest.size >= 2) { "usage: codeupipe-compile PATH... PIPELINE [--out FILE] [--package NAME]" }
    // "pricing" for "out/Pricing.kt"
    val name = out?.let { File(it).nameWithoutExtension.lowercase().replace(Regex("[^a-z0-9]"), "") }?.takeIf(::isPackage)
    require(packageName == null || isPackage(packageName)) { "$packageName is not the name of a package" }
    val run = CompileRun(rest.dropLast(1), rest.last(), packageName ?: name ?: "compiled")
    val module = CompilePipeline().run(run).module
    if (out == null) print(module) else File(out).writeText(module)
}

private fun isPackage(name: String): Boolean = name.split('.').all { Regex("[A-Za-z_][A-Za-z0-9_]*").matches(it) && it !in Keys.WORDS }

fun main(args: Array<String>) {
    val code = try {
        compile(args)
        0
    } catch (refusal: Refusal) {
        System.err.println(refusal.message)
        1
    } catch (error: IllegalArgumentException) {
        System.err.println(error.message)
        2
    } catch (error: IOException) {
        System.err.println(error.message)
        2
    }
    exitProcess(code)
}
