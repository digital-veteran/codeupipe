// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.lint

// codeupipe-lint checks Kotlin code that uses codeupipe.
//
//     codeupipe-lint [--exclude GLOB] [--disable RULE] [--strict] [--config FILE] [--rules] [paths...]
//
// With no paths, they come from the lint section of cup.config.json. Exit code: 0 no findings, 1 findings, 2 a path could
// not be read or the arguments cannot be used. A warning does not make the exit code 1, unless --strict is given.
import java.io.IOException
import kotlin.system.exitProcess

private class Arguments(var run: LintRun = LintRun(), var config: String? = null, var rules: Boolean = false)

// cup: allow-plain the entry of the program: it reads the arguments
private fun parse(given: Array<String>): Arguments {
    val out = Arguments()
    val left = given.iterator()
    while (left.hasNext()) {
        val arg = left.next()
        val name = arg.substringBefore('=')
        val value = {
            if ('=' in arg) {
                arg.substringAfter('=')
            } else {
                require(left.hasNext()) { "option '$name' needs a value" }
                left.next()
            }
        }
        when {
            !arg.startsWith("--") -> out.run.paths += arg
            name == "--exclude" -> out.run.exclude += value()
            name == "--disable" -> out.run.disable += value()
            name == "--config" -> out.config = value()
            arg == "--rules" -> out.rules = true
            arg == "--strict" -> out.run.strict = true
            else -> throw IllegalArgumentException("unknown option '$arg'")
        }
    }
    return out
}

// The config file stands in for the arguments only when no paths are given: a path that someone names is checked,
// whatever the file says.
// cup: allow-plain the entry of the program: it reads the config file
private fun addConfig(run: LintRun, file: String?) {
    val config = LintConfig.read(file ?: LintConfig.NAME)
    require(config != null || file == null) { "$file: no such file" }
    if (config == null) return
    run.paths = config.paths
    run.exclude = run.exclude.ifEmpty { config.exclude }
    run.disable = run.disable.ifEmpty { config.disable }
}

// cup: allow-plain the entry of the program: it reads the arguments, runs the pipeline and prints the result
private fun lint(given: Array<String>): Int {
    val arguments = parse(given)
    val run = arguments.run
    if (arguments.rules) {
        for (rule in Rule.entries) println("${rule.id}  ${rule.slug}")
        return 0
    }
    if (run.paths.isEmpty()) addConfig(run, arguments.config)
    require(run.paths.isNotEmpty()) { "give at least one path, or list them under lint.paths in ${LintConfig.NAME}" }
    for (id in run.disable) {
        require(Rule.entries.any { it.id == id }) { "no such rule: $id (the rules are listed by --rules)" }
    }
    val out = LintPipeline().run(run)
    println(out.report)
    System.err.print(out.errorReport)
    return out.exitCode
}

fun main(args: Array<String>) {
    val code = try {
        lint(args)
    } catch (error: IllegalArgumentException) {
        System.err.println("error: ${error.message}")
        2
    } catch (error: IOException) {
        System.err.println("error: ${error.message}")
        2
    }
    exitProcess(code)
}
