// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
package codeupipe.compile

import codeupipe.FilterOf

/**
 * Finds the keys that the steps name, and the type of each: that of the values that the steps write and read, when it is
 * one type.
 *
 * Reads sources, pipeline and plan. Writes keys.
 */
class TypeKeysFilter : FilterOf<CompileRun> {
    override fun call(payload: CompileRun) {
        val index = SourceIndex(payload.sources)
        val keys = Keys()
        val rewriter = StepRewriter(index, keys, ModuleParts(index), payload.dataName, payload.plan.waits)
        for (use in payload.plan.uses) rewriter.rewrite(use, use.type.name)
        for (ask in payload.plan.asks) {
            val key = keys.at(ask.key)
            // A question about a type says that the key can have another: it does not type a key by itself.
            if (ask.type != "ANY" && key.kind.name != ask.type) key.seen.add(KeyKind.ANY)
        }
        payload.keys = keys
    }
}
