// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <cctype>
#include <filesystem>
#include <map>
#include <string>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/refusal.hpp"

namespace cup_add {

/// Gives each component its class name and the paths of its two files (conformance/ADD.md, "Names").
///
/// Reads directory and components. Writes type_name, file_name, component_path and test_path of each
/// component.
struct NameComponentsFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        std::map<std::string, std::string> seen, files;
        for (Component& component : run.components) {
            component.type_name = type_name(component.kind, component.name);
            component.file_name = snake_case(component.type_name);
            const std::filesystem::path path =
                std::filesystem::path(run.directory) / (component.file_name + ".hpp");
            component.component_path = path.lexically_normal().generic_string();
            component.test_path = "tests/" + component.file_name + "_test.cpp";
            const auto [first, fresh] = seen.emplace(component.type_name, component.name);
            if (!fresh) {
                throw Refusal("Two components are " + component.type_name + ": " + first->second + " and " +
                              component.name + ".");
            }
            // HTTPGet and HttpGet are two classes, and http_get_filter.hpp is one file.
            const auto [other, free] = files.emplace(component.file_name, component.name);
            if (!free) {
                throw Refusal("Two components have the file " + component.file_name +
                              ".hpp: " + other->second + " and " + component.name + ".");
            }
        }
    }

    static std::string type_name(const std::string& kind, const std::string& name) {
        static const std::map<std::string, std::string> roles{{"filter", "Filter"},
                                                              {"predicate", "Predicate"},
                                                              {"tap", "Tap"},
                                                              {"hook", "Hook"},
                                                              {"pipeline", "Pipeline"}};
        if (kind == "valve") {
            throw Refusal(
                "A Valve is not a type. Make a Predicate and a Filter, and join them with "
                "add_valve(predicate, filter).");
        }
        if (kind == "payload" || kind == "state") {
            throw Refusal("The runtime makes the " + std::string(kind == "payload" ? "Payload" : "State") +
                          ". A user does not write one.");
        }
        const auto role = roles.find(kind);
        if (role == roles.end()) {
            throw Refusal("Unknown kind \"" + kind +
                          "\". The kinds are: filter, predicate, tap, hook, pipeline.");
        }
        std::string out;
        bool capital = true;
        if (name.empty() || !std::isalpha(static_cast<unsigned char>(name[0]))) refuse(name);
        for (const char c : name) {
            const auto byte = static_cast<unsigned char>(c);
            const bool part = c == '_' || c == '-';
            if (byte > 127 || !(std::isalnum(byte) || part)) refuse(name);
            if (!part) out += static_cast<char>(capital ? std::toupper(byte) : byte);
            capital = part;
        }
        if (out == role->second) {
            throw Refusal("The name \"" + name + "\" is only the role, and the runtime has a type " + out +
                          ". Give the component a name of its own, such as Discount.");
        }
        return out.ends_with(role->second) ? out : out + role->second;
    }

    /// The rule of the linter (CUP-I006): "HTTPGetFilter" gives "http_get_filter".
    static std::string snake_case(const std::string& name) {
        const auto upper = [&](std::size_t at) {
            return at < name.size() && name[at] >= 'A' && name[at] <= 'Z';
        };
        const auto lower = [&](std::size_t at) {
            return at < name.size() && name[at] >= 'a' && name[at] <= 'z';
        };
        std::string out;
        for (std::size_t i = 0; i < name.size(); ++i) {
            if (i > 0 && upper(i) && (!upper(i - 1) || lower(i + 1))) out += '_';
            out += static_cast<char>(std::tolower(static_cast<unsigned char>(name[i])));
        }
        return out;
    }

 private:
    [[noreturn]] static void refuse(const std::string& name) {
        throw Refusal(
            "The name \"" + name +
            "\" cannot be used. A name starts with a letter, and has only letters, digits, _ and -.");
    }
};

}  // namespace cup_add
