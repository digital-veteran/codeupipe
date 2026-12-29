// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include "codeupipe/codeupipe.hpp"
#include "cup_compile/compile_run.hpp"
#include "cup_compile/names.hpp"
#include "cup_compile/source_index.hpp"
#include "cup_compile/step_rewriter.hpp"
#include "cup_compile/step_uses.hpp"

namespace cup_compile {

/// Finds the keys that the steps name, and the type of each: that of the values that the steps write and
/// read, when it is one type.
///
/// Reads sources and plan. Writes keys.
struct TypeKeysFilter : codeupipe::FilterOf<CompileRun> {
    void call(CompileRun& run) const override {
        const SourceIndex index(run.sources);
        Uses unused;
        StepRewriter rewriter(index, run.keys, unused, data_name(run));
        each_step(run.plan, [&](StepUse& use) { rewriter.rewrite(use, use.type->name); });
        each_ask(run.plan, [&](const KeyAsk& ask) {
            Key& key = run.keys.at(ask.key);
            const KeyKind wanted = ask.type == "number"    ? KeyKind::number
                                   : ask.type == "boolean" ? KeyKind::boolean
                                   : ask.type == "string"  ? KeyKind::string
                                                           : KeyKind::any;
            // A question about a type says that the key can have another: it does not type a key by itself.
            if (!ask.type.empty() && key.kind() != wanted) key.seen.insert(KeyKind::any);
        });
    }
};

}  // namespace cup_compile
