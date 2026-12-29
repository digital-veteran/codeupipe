// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf

/**
 * Reads "<kind> <name> [dir] [--description TEXT]". The description can come before or after the others.
 *
 * Reads args. Writes components (one) and directory.
 */
class ParseArgumentsFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        val rest = ArrayList<String>()
        var description = ""
        val left = payload.args.iterator()
        while (left.hasNext()) {
            val arg = left.next()
            when {
                arg == "--description" -> {
                    if (!left.hasNext()) throw Refusal("--description needs a text after it.")
                    description = left.next()
                }
                arg.startsWith("--description=") -> description = arg.substringAfter('=')
                arg.startsWith("--") -> throw Refusal("Unknown option $arg. The options are: --description, --layout.")
                else -> rest.add(arg)
            }
        }
        if (rest.isEmpty()) throw Refusal("codeupipe add needs a kind: filter, predicate, tap, hook or pipeline.")
        if (rest.size == 1) throw Refusal("codeupipe add needs a name for the ${rest[0]}.")
        if (rest.size > 3) throw Refusal("Too many arguments: the arguments are a kind, a name and a directory.")
        if (rest.size == 3) payload.directory = rest[2]
        payload.components = listOf(Component(rest[0], rest[1], description))
    }
}
