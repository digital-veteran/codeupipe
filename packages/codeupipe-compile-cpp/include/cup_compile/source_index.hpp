// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <optional>
#include <set>
#include <string>
#include <string_view>
#include <vector>

#include "cup_compile/refusal.hpp"
#include "cup_compile/source_file.hpp"
#include "cup_syntax/scanner.hpp"

namespace cup_compile {

/// Finds a declaration of the top level by its name, in all the files.
class SourceIndex {
 public:
    // cup: allow-plain shared by the Filters: it finds a declaration
    explicit SourceIndex(const std::vector<SourcePtr>& sources) : sources_(sources) {
        for (const SourcePtr& file : sources) {
            namespaces_.insert(file->declarations.namespaces.begin(), file->declarations.namespaces.end());
        }
    }

    struct FoundClass {
        SourcePtr file;
        const cup_syntax::Class* type;
    };

    // cup: allow-plain shared by the Filters: it finds a declaration
    std::optional<FoundClass> find_class(const std::string& name) const {
        std::optional<FoundClass> found;
        for (const SourcePtr& file : sources_) {
            for (const cup_syntax::Class& type : file->declarations.classes) {
                if (type.name != name) continue;
                if (found)
                    throw Refusal(*file, type.name_at,
                                  "`" + name + "` is declared two times. Give the files of one pipeline");
                found = FoundClass{file, &type};
            }
        }
        return found;
    }

    struct FoundConstant {
        SourcePtr file;
        const cup_syntax::Variable* variable;
    };
    // cup: allow-plain shared by the Filters: it finds a declaration
    std::optional<FoundConstant> find_variable(const std::string& name) const {
        for (const SourcePtr& file : sources_) {
            for (const cup_syntax::Variable& variable : file->declarations.variables) {
                if (variable.name == name) return FoundConstant{file, &variable};
            }
        }
        return std::nullopt;
    }

    /// A function, a type or an alias of the top level, that code can use. mutable_at is for a variable that
    /// is not a constant.
    struct Unit {
        SourcePtr file;
        cup_syntax::Range all;
        bool is_variable_state = false;
        std::string role;
    };
    // cup: allow-plain shared by the Filters: it finds a declaration
    std::vector<Unit> find_units(const std::string& name) const {
        std::vector<Unit> found;
        for (const SourcePtr& file : sources_) {
            const cup_syntax::Declarations& all = file->declarations;
            for (const auto& type : all.classes) {
                if (type.name == name) found.push_back({file, type.all, false, role_of(type)});
            }
            for (const auto& function : all.functions) {
                if (function.name == name && function.owner.empty())
                    found.push_back({file, function.all, false, ""});
            }
            for (const auto& variable : all.variables) {
                if (variable.name == name)
                    found.push_back({file, variable.all, !is_constant(*file, variable), ""});
            }
            for (const auto& other : all.others) {
                if (other.name != name ||
                    cup_syntax::code_of(file->code, other.all).find("codeupipe::") != std::string::npos) {
                    continue;
                }
                found.push_back({file, other.all, false, ""});
            }
        }
        return found;
    }

    bool is_namespace(std::string_view name) const { return namespaces_.contains(std::string(name)); }

    // cup: allow-plain shared by the Filters: it finds a declaration
    static bool is_constant(const SourceFile& file, const cup_syntax::Variable& variable) {
        for (std::size_t i = variable.type.first; i < variable.type.last; ++i) {
            if (file.code.at(i).is("const") || file.code.at(i).is("constexpr")) return true;
        }
        return false;
    }

    /// "Filter" for a class that derives from codeupipe::Filter, "FilterOf" for one with data of its own.
    // cup: allow-plain shared by the Filters: it finds a declaration
    static std::string role_of(const cup_syntax::Class& type) {
        for (const std::string& base : type.bases) {
            const std::string name = cup_syntax::last_name(base);
            for (const char* role : {"Pipeline", "Hook", "Filter", "Tap", "Predicate"}) {
                if (name == role || name == std::string(role) + "Of") return name;
            }
        }
        return "";
    }

 private:
    const std::vector<SourcePtr>& sources_;
    std::set<std::string> namespaces_;
};

}  // namespace cup_compile
