// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <sstream>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/refusal.hpp"

namespace cup_add {

/// Checks the keys of the layout and the shape of each (conformance/ADD.md, "The keys").
///
/// Reads layout. Writes directory and components.
struct CheckLayoutFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        const Value::Map& layout = run.layout.as_map();
        known_keys(layout, {"lang", "root", "components"}, "the layout");
        const auto lang = layout.find("lang");
        if (lang == layout.end()) throw Refusal("The layout has no lang:. For this command it is lang: cpp.");
        if (lang->second != Value("cpp")) {
            throw Refusal("The layout is for " + shown(lang->second) +
                          ", and this is codeupipe add for cpp.");
        }
        if (const auto root = layout.find("root"); root != layout.end()) {
            run.directory = root->second.string_or("");
            if (run.directory.empty()) throw Refusal("root: is a directory, such as src/pricing.");
        }
        const auto listed = layout.find("components");
        if (listed == layout.end() || !listed->second.is_list() || listed->second.as_list().empty()) {
            throw Refusal("components: is a list with one component or more, each with kind: and name:.");
        }
        for (const Value& item : listed->second.as_list()) run.components.push_back(component(item));
    }

 private:
    using Value = codeupipe::Value;

    static std::string shown(const Value& value) {
        std::ostringstream out;
        if (value.is_string()) {
            out << value.as_string();
        } else {
            out << value;
        }
        return out.str();
    }

    static void known_keys(const Value::Map& map, const std::vector<std::string_view>& keys,
                           const std::string& label) {
        std::string unknown, known;
        for (const auto& [key, value] : map) {
            if (std::ranges::find(keys, key) == keys.end()) unknown += (unknown.empty() ? "" : ", ") + key;
        }
        if (unknown.empty()) return;
        for (std::string_view key : keys) known += (known.empty() ? "" : ", ") + std::string(key);
        throw Refusal("Unknown key " + unknown + " in " + label + ". The keys are: " + known + ".");
    }

    static Component component(const Value& item) {
        if (!item.is_map()) {
            throw Refusal("A component is a mapping with kind: and name:, not " + shown(item) + ".");
        }
        const Value::Map& map = item.as_map();
        const auto get = [&](const char* key) {
            const auto found = map.find(key);
            return found == map.end() ? Value() : found->second;
        };
        const std::string name = get("name").string_or("");
        const std::string label = name.empty() ? "component with no name" : "component " + name;
        known_keys(map, {"kind", "name", "description", "steps", "hooks"}, "the " + label);
        for (const char* key : {"kind", "name"}) {
            if (!get(key).is_string()) throw Refusal("The " + label + " has no " + key + ":.");
        }
        Component out;
        out.kind = get("kind").as_string();
        out.name = name;
        if (map.contains("description")) {
            if (!get("description").is_string())
                throw Refusal("The description of the " + label + " is not a text.");
            out.description = get("description").as_string();
        }
        for (const char* key : {"steps", "hooks"}) {
            if (!map.contains(key)) continue;
            if (out.kind != "pipeline") {
                throw Refusal(std::string(key) + ": is only for a pipeline, and " + name + " is a " +
                              out.kind + ".");
            }
            if (!get(key).is_list())
                throw Refusal("The " + std::string(key) + " of " + name + " are a list of names.");
        }
        if (map.contains("steps")) {
            const Value steps = get("steps");
            for (const Value& one : steps.as_list()) out.steps.push_back(step(one, name));
        }
        if (map.contains("hooks")) {
            const Value hooks = get("hooks");
            for (const Value& hook : hooks.as_list()) {
                if (!hook.is_string()) throw Refusal("The hooks of " + name + " are a list of names.");
                out.hooks.push_back(hook.as_string());
            }
        }
        return out;
    }

    static LayoutStep step(const Value& given, const std::string& of) {
        if (given.is_string()) return {given.as_string(), "", ""};
        if (given.is_map() && given.as_map().size() == 1 && given.as_map().contains("valve")) {
            const Value& pair = given.as_map().at("valve");
            if (pair.is_list() && pair.as_list().size() == 2 && pair.as_list()[0].is_string() &&
                pair.as_list()[1].is_string()) {
                return {"", pair.as_list()[0].as_string(), pair.as_list()[1].as_string()};
            }
        }
        throw Refusal("The step " + shown(given) + " of " + of +
                      " cannot be read. A step is a name, or valve: [Predicate, Filter].");
    }
};

}  // namespace cup_add
