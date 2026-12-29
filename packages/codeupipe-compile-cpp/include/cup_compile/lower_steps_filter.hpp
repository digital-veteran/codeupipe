// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <map>
#include <set>
#include <string>

#include "codeupipe/codeupipe.hpp"
#include "cup_compile/compile_run.hpp"
#include "cup_compile/names.hpp"
#include "cup_compile/source_index.hpp"
#include "cup_compile/step_rewriter.hpp"
#include "cup_compile/step_uses.hpp"

namespace cup_compile {

/// Writes each step as a class on the struct. Two uses of a step with the same keys share a class.
///
/// Reads sources, plan and keys. Writes classes, helpers, includes, uses_... and the lowered name of each
/// step.
struct LowerStepsFilter : codeupipe::FilterOf<CompileRun> {
    void call(CompileRun& run) const override {
        const SourceIndex index(run.sources);
        Uses uses;
        StepRewriter rewriter(index, run.keys, uses, data_name(run));
        std::map<std::string, std::string> written;
        std::set<std::string> names{"Value", "State", "StepFailure", "Observer", data_name(run)};
        each_step(run.plan, [&](StepUse& use) {
            for (std::string& argument : use.arguments) argument = rewriter.argument(argument);
            const std::string same = rewriter.rewrite(use, use.type->name);
            if (const auto found = written.find(same); found != written.end()) {
                use.lowered = found->second;
                return;
            }
            std::string name = use.type->name;
            for (int count = 2; !names.insert(name).second; ++count)
                name = use.type->name + "_" + std::to_string(count);
            use.lowered = written[same] = name;
            run.classes.push_back(rewriter.rewrite(use, name));
        });
        lower_asks(run.plan, run.keys);
        for (const std::string& name : names) {
            if (uses.helper_names.contains(name))
                throw Refusal("`" + name + "` is a name of the module too. Give it another name");
        }
        run.helpers = uses.helpers;
        run.uses_value = uses.value;
        run.uses_map = uses.map;
        run.uses_copy_merge = uses.merge;
        for (const SourcePtr& file : run.sources) {
            if (uses.includes.contains(file->code.path)) add_includes(run, *file);
        }
    }

 private:
    static void lower_asks(PipelinePlan& plan, Keys& keys) {
        for (PlannedStep& step : plan.steps) {
            if (step.nested) lower_asks(*step.nested, keys);
            if (!step.ask) continue;
            const Key& key = keys.at(step.ask->key);
            const std::string& type = step.ask->type;
            const std::string field = "data." + key.field;
            if (type.empty() || key.typed()) {
                step.lowered_ask = field + ".has_value()";
            } else if (type == "null") {
                step.lowered_ask = field + " && " + field + "->is_null()";
            } else {
                step.lowered_ask = "cup_get(" + field + ").is_" + (type == "boolean" ? "bool" : type) + "()";
            }
        }
    }

    // The includes of a file that has a step: not codeupipe, and not another file of the pipeline.
    static void add_includes(CompileRun& run, const SourceFile& file) {
        for (const cup_syntax::Include& include : file.code.includes) {
            const std::string name = include.path.substr(1, include.path.size() - 2);
            bool ours = name.starts_with("codeupipe/");
            for (const SourcePtr& other : run.sources) {
                const std::string last = "/" + name.substr(name.rfind('/') + 1);
                ours = ours || (include.path[0] == '"' && ("/" + other->code.path).ends_with(last));
            }
            if (!ours) run.includes.insert(include.path);
        }
        for (const cup_syntax::Other& other : file.declarations.others) {
            const std::string text = cup_syntax::line_of(file.code, other.all);
            const bool names =
                text.starts_with("using namespace") && text.find("codeupipe") == std::string::npos;
            if (names && std::ranges::find(run.helpers, text) == run.helpers.end())
                run.helpers.insert(run.helpers.begin(), text);
        }
    }
};

}  // namespace cup_compile
