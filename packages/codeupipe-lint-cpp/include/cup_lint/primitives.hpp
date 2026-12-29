// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <array>
#include <filesystem>
#include <string>
#include <string_view>
#include <vector>

#include "cup_lint/lint_source.hpp"
#include "cup_syntax/declarations.hpp"

namespace cup_lint {

/// A class at the top level of a file that is a primitive. role is "Filter", "Tap", "Predicate", "Hook" or
/// "Pipeline".
struct Primitive {
    std::string role;
    const cup_syntax::Class* type = nullptr;
};

inline constexpr std::array<std::string_view, 5> roles{"Pipeline", "Hook", "Filter", "Tap", "Predicate"};

/// The role that a class has from its bases: Filter for codeupipe::Filter and codeupipe::FilterOf<Order>. It
/// is
/// "" for a class that is not a primitive.
// cup: allow-plain shared by the analysis Filters: it says which primitive a class is, from its bases
inline std::string role_of(const cup_syntax::Class& type) {
    for (std::string_view role : roles) {
        for (const std::string& base : type.bases) {
            const std::string name = cup_syntax::last_name(base);
            if (name == role || name == std::string(role) + "Of") return std::string(role);
        }
    }
    return "";
}

/// The role that a name ends with, or "". A method that is defined outside of its class ("void
/// DiscountFilter::call(..)") has only the name of the class.
// cup: allow-plain shared by the analysis Filters: it says which primitive a class is, from its name
inline std::string role_in(std::string_view name) {
    for (std::string_view role : roles) {
        if (name.ends_with(role)) return std::string(role);
    }
    return "";
}

// cup: allow-plain shared by the analysis Filters: the primitives of a file
inline std::vector<Primitive> primitives_in(const LintSource& source) {
    std::vector<Primitive> found;
    for (const cup_syntax::Class& type : source.declarations.classes) {
        if (std::string role = role_of(type); !role.empty()) found.push_back({role, &type});
    }
    return found;
}

/// A method of a primitive, with a body.
struct StepMethod {
    std::string role;
    std::string type;
    const cup_syntax::Class* declared = nullptr;
    const cup_syntax::Function* method = nullptr;
};

/// The methods of the primitives of a file, also those that are defined outside of their class.
// cup: allow-plain shared by the analysis Filters: the methods of the primitives of a file
inline std::vector<StepMethod> step_methods_in(const LintSource& source) {
    std::vector<StepMethod> found;
    const std::vector<Primitive> primitives = primitives_in(source);
    for (const Primitive& primitive : primitives) {
        for (const cup_syntax::Function& method : primitive.type->functions) {
            if (method.body) found.push_back({primitive.role, primitive.type->name, primitive.type, &method});
        }
    }
    for (const cup_syntax::Function& function : source.declarations.functions) {
        if (function.owner.empty() || !function.body) continue;
        StepMethod one{role_in(function.owner), function.owner, nullptr, &function};
        for (const Primitive& primitive : primitives) {
            if (primitive.type->name == function.owner)
                one.role = primitive.role, one.declared = primitive.type;
        }
        if (!one.role.empty()) found.push_back(one);
    }
    return found;
}

/// A file of tests: its name ends with _test.
inline bool is_test_file(const std::string& path) {
    return std::filesystem::path(path).stem().string().ends_with("_test");
}

}  // namespace cup_lint
