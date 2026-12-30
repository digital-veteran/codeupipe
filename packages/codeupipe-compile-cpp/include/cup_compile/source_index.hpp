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
        std::optional<FoundConstant> found;
        for (const SourcePtr& file : sources_) {
            for (const cup_syntax::Variable& variable : file->declarations.variables) {
                if (variable.name != name) continue;
                // Two namespaces can each have one: the name alone does not say which.
                if (found) return std::nullopt;
                found = FoundConstant{file, &variable};
            }
        }
        return found;
    }

    /// A function, a type or an alias of the top level, that code can use. is_variable_state is for a
    /// variable that is not a constant.
    struct Unit {
        SourcePtr file;
        cup_syntax::Range all;
        bool is_variable_state = false;
        std::string role;
        /// The namespaces around it.
        std::string scope = "";
        /// The token of a value in it that a run can change, or 0: "static int count".
        std::size_t keeps = 0;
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
        for (Unit& unit : found) {
            unit.scope = scope_of(*unit.file, unit.all.first);
            unit.keeps = keeps(*unit.file, name);
        }
        return found;
    }

    /// Calls visit(file, method) for each method of each class of the files.
    template <class Visit>
    // cup: allow-plain shared by the Filters: a walk of the classes
    void each_method(const Visit& visit) const {
        for (const SourcePtr& file : sources_) {
            for (const auto& type : file->declarations.classes) each_method(*file, type, visit);
        }
    }

    /// The token of a value in code that stays from one run to the next, or 0: "static int count".
    // cup: allow-plain shared by the Filters: it reads the code of a function
    static std::size_t static_in(const SourceFile& file, cup_syntax::Range code) {
        for (std::size_t i = code.first; i < code.last; ++i) {
            const bool constant = file.code.at(i + 1).is("const") || file.code.at(i + 1).is("constexpr");
            if ((file.code.at(i).is("static") && !constant) || file.code.at(i).is("thread_local")) return i;
        }
        return 0;
    }

    /// The same for a class: a static or a mutable member, or a static variable of a method.
    // cup: allow-plain shared by the Filters: it reads the code of a class
    static std::size_t static_in(const SourceFile& file, const cup_syntax::Class& type) {
        for (const auto& member : type.variables) {
            for (std::size_t i = member.type.first; i < member.type.last; ++i) {
                if (file.code.at(i).is("mutable")) return member.name_at;
                if (file.code.at(i).is("static") && !is_constant(file, member)) return member.name_at;
            }
        }
        for (const auto& method : type.functions) {
            if (!method.body) continue;
            if (const std::size_t found = static_in(file, *method.body)) return found;
        }
        for (const auto& inner : type.classes) {
            if (const std::size_t found = static_in(file, inner)) return found;
        }
        return 0;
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
    template <class Visit>
    // cup: allow-plain shared by the Filters: a walk of the classes
    static void each_method(const SourceFile& file, const cup_syntax::Class& type, const Visit& visit) {
        for (const auto& method : type.functions) visit(file, method);
        for (const auto& inner : type.classes) each_method(file, inner, visit);
    }

    // cup: allow-plain shared by the Filters: it finds a declaration
    static std::string scope_of(const SourceFile& file, std::size_t token) {
        std::string scope;
        for (const auto& [open, close] : file.code.pairs) {
            if (open >= token) break;
            if (close < token || !file.code.at(open).is("{")) continue;
            std::size_t first = open;
            while (first > 0 && (file.code.at(first - 1).is_word() || file.code.at(first - 1).is("::")) &&
                   !file.code.at(first - 1).is("namespace")) {
                --first;
            }
            scope += cup_syntax::line_of(file.code, {first, open}) + "::";
        }
        return scope;
    }

    // cup: allow-plain shared by the Filters: it finds a value that a run can change
    static std::size_t keeps(const SourceFile& file, const std::string& name) {
        for (const auto& type : file.declarations.classes) {
            if (type.name != name) continue;
            if (const std::size_t found = static_in(file, type)) return found;
        }
        for (const auto& function : file.declarations.functions) {
            if (function.name != name || !function.body) continue;
            if (const std::size_t found = static_in(file, *function.body)) return found;
        }
        for (const auto& variable : file.declarations.variables) {
            if (variable.name != name) continue;
            if (const std::size_t found = static_in(file, variable.value)) return found;
        }
        return 0;
    }

    const std::vector<SourcePtr>& sources_;
    std::set<std::string> namespaces_;
};

}  // namespace cup_compile
