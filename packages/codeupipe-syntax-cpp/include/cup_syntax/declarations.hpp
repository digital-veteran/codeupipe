// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <cstddef>
#include <optional>
#include <string>
#include <vector>

#include "cup_syntax/token.hpp"

namespace cup_syntax {

struct Parameter {
    /// The type, without the name: "const codeupipe::Payload&".
    Range type;
    /// "" when it has no name.
    std::string name;
    std::size_t name_at = 0;
    /// The default value, without its "=".
    Range value;
};

struct Function {
    std::string name;
    std::size_t name_at = 0;
    /// The class in "void X::call() {}", or "".
    std::string owner;
    /// All of it: from the template or the type, to the end of the body or the ";".
    Range all;
    std::vector<Parameter> parameters;
    /// From after the ")" of the parameters to the body, its ";" or its ":".
    Range qualifiers;
    /// The entries of a constructor: "rate_(rate)".
    struct Initializer {
        std::string name;
        Range value;
    };
    std::vector<Initializer> initializers;
    /// Inside of the braces. No value for a declaration.
    std::optional<Range> body;
};

struct Variable {
    std::string name;
    std::size_t name_at = 0;
    Range all;
    /// The words and the type before the name.
    Range type;
    /// What gives the value: after "=", or inside of "{}" or "()".
    Range value;
};

struct Class {
    std::string name;
    std::size_t name_at = 0;
    /// From "template", "class" or "struct" to the ";".
    Range all;
    /// The names of the bases as they are written, without "public": "codeupipe::Filter".
    std::vector<std::string> bases;
    /// From ":" to the "{". Empty when there are no bases.
    Range base_clause;
    /// Inside of the braces.
    Range body;
    bool is_template = false;
    std::vector<Function> functions;
    std::vector<Variable> variables;
    std::vector<Class> classes;
};

/// Another declaration at the top level: "using std::string;", "enum class Tier {..};".
struct Other {
    /// The name that it declares, or "".
    std::string name;
    Range all;
};

/// What the top level of a file declares, in its namespaces.
struct Declarations {
    std::vector<Class> classes;
    std::vector<Function> functions;
    std::vector<Variable> variables;
    std::vector<Other> others;
    std::vector<std::string> namespaces;
};

/// The last name in a base or a type, without template arguments: "codeupipe::FilterOf<Order>" gives
/// "FilterOf".
inline std::string last_name(std::string_view name) {
    name = name.substr(0, name.find('<'));
    const std::size_t at = name.rfind("::");
    if (at != std::string_view::npos) name.remove_prefix(at + 2);
    while (!name.empty() && name.back() == ' ') name.remove_suffix(1);
    return std::string(name);
}

}  // namespace cup_syntax
