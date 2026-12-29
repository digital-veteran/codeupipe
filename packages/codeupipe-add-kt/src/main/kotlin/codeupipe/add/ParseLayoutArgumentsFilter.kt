// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.add

import codeupipe.FilterOf

/**
 * Finds the file after --layout, or in --layout=FILE.
 *
 * Reads args. Writes layoutPath.
 */
class ParseLayoutArgumentsFilter : FilterOf<AddRun> {
    override fun call(payload: AddRun) {
        val left = payload.args.iterator()
        while (left.hasNext()) {
            val arg = left.next()
            payload.layoutPath = when {
                arg == "--layout" -> if (left.hasNext()) left.next() else throw Refusal("--layout needs a file after it.")
                arg.startsWith("--layout=") -> arg.substringAfter('=')
                else -> throw Refusal("--layout takes no kind, name, dir or --description: they are in the layout.")
            }
        }
    }
}
