// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <filesystem>
#include <map>
#include <set>
#include <sstream>
#include <string>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"

namespace cup_add {

/// Gives the text of the two files of each component. The component does nothing, and its test fails on
/// purpose (conformance/ADD.md).
///
/// Reads components. Writes component_text and test_text of each component.
struct RenderFilesFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        for (Component& component : run.components) {
            component.component_text =
                component.kind == "pipeline" ? pipeline(component, run) : step(component);
            component.test_text = test(component);
        }
    }

 private:
    static std::string header(const Component& component) {
        std::string text = component.description;
        if (text.find_first_not_of(" \t\r\n") == std::string::npos)
            text = "TODO: say what " + component.type_name + " does.";
        text.erase(text.find_last_not_of(" \t\r\n") + 1);
        std::string out = "// " + component.type_name + ": ", line;
        std::istringstream lines(text);
        for (bool first = true; std::getline(lines, line); first = false) {
            line.erase(line.find_last_not_of(" \t\r") + 1);
            out += first ? line : line.empty() ? "\n//" : "\n// " + line;
            // A backslash at the end of a line carries the comment on, over the code below it.
            if (line.ends_with('\\')) out += ".";
        }
        return out + "\n#pragma once\n\n";
    }

    static std::string step(const Component& component) {
        struct Template {
            std::string role;
            std::string says;
            std::string methods;
        };
        static const std::map<std::string, Template> templates{
            {"filter",
             {"Filter", "it changes nothing yet",
              "    void call(codeupipe::Payload& /*payload*/) const override {}\n"}},
            {"predicate",
             {"Predicate", "its answer is always no",
              "    bool test(const codeupipe::Payload& /*payload*/) const override { return false; }\n"}},
            {"tap",
             {"Tap", "it reads nothing yet",
              "    void observe(const codeupipe::Payload& /*payload*/) const override {}\n"}},
            {"hook",
             {"Hook", "it does nothing at each event",
              "    void before(std::string_view /*step*/, const codeupipe::Payload& /*payload*/) const "
              "override {}\n"
              "    void after(std::string_view /*step*/, const codeupipe::Payload& /*payload*/) const "
              "override {}\n"
              "    void on_error(std::string_view /*step*/, std::exception_ptr /*error*/,\n"
              "                  const codeupipe::Payload& /*payload*/) const override {}\n"}}};
        const Template& used = templates.at(component.kind);
        const std::string& type = component.type_name;
        std::string out = header(component);
        if (component.kind == "hook") out += "#include <exception>\n#include <string_view>\n\n";
        return out + "#include \"codeupipe/codeupipe.hpp\"\n\n/// " + type + " is a " + used.role + ": " +
               used.says + ".\nstruct " + type + " : codeupipe::" + used.role + " {\n" + used.methods +
               "};\n";
    }

    static std::string pipeline(const Component& component, const AddRun& run) {
        const std::string& type = component.type_name;
        std::set<std::string> includes{"codeupipe/codeupipe.hpp"};
        std::string calls;
        for (const StepCall& call : component.calls) {
            std::string given;
            for (const std::string& used : call.types) {
                given += (given.empty() ? "" : ", ") + used + "()";
                const auto found = std::ranges::find(run.components, used, &Component::type_name);
                includes.insert(found->file_name + ".hpp");
            }
            calls += (calls.empty() ? "" : "\n        ") + call.method + "(" + given + ");";
        }
        std::string out = header(component);
        for (const std::string& file : includes) out += "#include \"" + file + "\"\n";
        if (calls.empty()) {
            return out + "\n/// " + type + " is a Pipeline with no steps yet.\nclass " + type +
                   " : public codeupipe::Pipeline {};\n";
        }
        // One short step is on the line of the constructor, as clang-format has it.
        const bool one = component.calls.size() == 1 && calls.size() + type.size() < 95;
        const std::string body = one ? " " + calls + " }" : "\n        " + calls + "\n    }";
        return out + "\n/// " + type + " is a Pipeline: its steps come from the layout.\nclass " + type +
               " : public codeupipe::Pipeline {\n public:\n    " + type + "() {" + body + "\n};\n";
    }

    static std::string test(const Component& component) {
        const std::filesystem::path path(component.component_path);
        const std::string include =
            path.is_absolute() ? path.generic_string() : path.lexically_relative("tests").generic_string();
        return "// The acceptance case of " + component.type_name + ".\n#include \"" + include +
               "\"\n\n#include <iostream>\n\nint main() {\n    " + component.type_name +
               " made;\n    static_cast<void>(made);\n    std::cerr << \"Write the acceptance case for " +
               component.type_name + ".\\n\";\n    return 1;\n}\n";
    }
};

}  // namespace cup_add
