// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

// cup-add is "codeupipe add" for Kotlin (conformance/ADD.md).
//
//     cup-add <kind> <name> [dir] [--description TEXT]
//     cup-add --layout cup.layout.yaml
//
// It runs in the root of the project and prints each file that it made. Exit code: 0 the files are made, 1 a file exists,
// 2 the arguments cannot be used. With 1 or 2 nothing is written. With --layout, a file that exists is kept.
import kotlin.system.exitProcess

// cup: allow-plain the entry of the program: it runs the pipeline and prints what it did
fun main(args: Array<String>) {
    val given = AddRun(args = args.toList())
    // "--description --layout" is a description.
    val options = args.filterIndexed { i, _ -> i == 0 || args[i - 1] != "--description" }
    val isLayout = options.any { it == "--layout" || it.startsWith("--layout=") }
    val done = try {
        if (isLayout) LayoutPipeline().run(given) else AddPipeline().run(given)
    } catch (refusal: Refusal) {
        System.err.println(refusal.message)
        exitProcess(refusal.exitCode)
    }
    for (path in done.kept) {
        val stale = ", and its steps are not those of the layout. Change the file: the command does not write it again."
        System.err.println("$path exists, kept" + if (path in done.stale) stale else "")
    }
    done.written.forEach(::println)
}
