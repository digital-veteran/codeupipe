// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <set>
#include <string>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/refusal.hpp"

namespace cup_add {

/// Gives the calls of each pipeline of a layout: a name in steps or hooks is a component of the file, by its
/// name or its class name. A pipeline that has itself as a step is refused.
///
/// Reads components. Writes calls of each component.
struct ResolveStepsFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        for (Component& component : run.components) component.calls = calls_of(component, run.components);
        std::set<std::string> done;
        for (const Component& component : run.components) refuse_a_loop(component, run.components, {}, done);
    }

 private:
    using Components = std::vector<Component>;

    static const Component& find(const std::string& name, const Components& all, const Component& of) {
        for (const Component& one : all) {
            if (one.name == name || one.type_name == name) return one;
        }
        throw Refusal(name + ", a step of " + of.name + ", is not a component of the layout.");
    }

    static std::vector<StepCall> calls_of(const Component& component, const Components& all) {
        std::vector<StepCall> calls;
        for (const LayoutStep& step : component.steps) {
            if (step.name.empty()) {
                const Component &predicate = find(step.predicate, all, component),
                                &filter = find(step.filter, all, component);
                for (const auto& [used, wanted] :
                     {std::pair(&predicate, "predicate"), std::pair(&filter, "filter")}) {
                    if (used->kind == wanted) continue;
                    throw Refusal("valve: [" + step.predicate + ", " + step.filter + "] in " +
                                  component.name + ": a valve is [Predicate, Filter], and " + used->name +
                                  " is a " + used->kind + ", not a " + wanted + ".");
                }
                calls.push_back({"add_valve", {predicate.type_name, filter.type_name}});
                continue;
            }
            const Component& used = find(step.name, all, component);
            if (used.kind == "predicate") {
                throw Refusal(used.name + " is a predicate. A predicate is not a step: put it in a valve: [" +
                              used.name + ", Filter].");
            }
            if (used.kind == "hook") {
                throw Refusal(used.name + " is a hook. A hook is not a step: put it in hooks: of " +
                              component.name + ".");
            }
            calls.push_back({"add_" + used.kind, {used.type_name}});
        }
        for (const std::string& name : component.hooks) {
            const Component& hook = find(name, all, component);
            if (hook.kind != "hook") {
                throw Refusal(name + " in the hooks of " + component.name + " is a " + hook.kind +
                              ", not a hook.");
            }
            calls.push_back({"use_hook", {hook.type_name}});
        }
        return calls;
    }

    static void refuse_a_loop(const Component& component, const Components& all,
                              std::vector<std::string> path, std::set<std::string>& done) {
        // A pipeline can be a step of many others. One look at it is enough.
        if (done.contains(component.type_name)) return;
        const auto before = std::ranges::find(path, component.type_name);
        const bool loop = before != path.end();
        path.push_back(component.type_name);
        if (loop) {
            std::string shown;
            for (auto at = std::ranges::find(path, component.type_name); at != path.end(); ++at) {
                shown += (shown.empty() ? "" : " -> ") + *at;
            }
            throw Refusal("A pipeline has itself as a step: " + shown + ".");
        }
        for (const StepCall& call : component.calls) {
            if (call.method == "add_pipeline")
                refuse_a_loop(find(call.types[0], all, component), all, path, done);
        }
        done.insert(component.type_name);
    }
};

}  // namespace cup_add
