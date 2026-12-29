// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <array>
#include <string>
#include <string_view>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"
#include "cup_lint/primitives.hpp"
#include "cup_lint/rules.hpp"

namespace cup_lint {

/// Finds logic that is not in a primitive: CUP-I008, a warning.
///
/// Logic is an if, a switch, a for, a while, a do or a goto. Logic in a lambda counts for the function around
/// it.
/// "?:", "&&" and "||" are not logic.
///
/// Flagged, once each: a function, a method of a class that is not a primitive, and the first variable of the
/// top level whose value has logic. Not flagged: a method of a primitive, also one that is defined outside of
/// its class, code with no logic, and a file of tests.
///
/// Reads sources. Writes findings.
struct AnalyzePlainLogicFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        for (const auto& source : run.sources) {
            if (!is_test_file(source->code.path)) check(*source, run.findings);
        }
    }

 private:
    static void check(const LintSource& source, std::vector<Finding>& findings) {
        const auto flag = [&](std::size_t at, const std::string& what) {
            findings.push_back(make_finding(source, at, "CUP-I008", what));
        };
        for (const cup_syntax::Function& function : source.declarations.functions) {
            if (!function.body || !has_logic(source, *function.body)) continue;
            if (function.owner.empty()) {
                flag(function.name_at,
                     "Function `" + function.name + "` has logic that is not in a primitive");
            } else if (role_in(function.owner).empty() && !is_primitive(source, function.owner)) {
                flag(function.name_at, method_text(function.owner, function.name));
            }
        }
        for (const cup_syntax::Class& type : source.declarations.classes) {
            if (role_of(type).empty()) check_class(source, type, flag);
        }
        for (const cup_syntax::Variable& variable : source.declarations.variables) {
            if (!has_logic(source, variable.value)) continue;
            flag(variable.name_at, "Variable `" + variable.name + "` has logic that is not in a primitive");
            break;
        }
    }

    template <class Flag>
    static void check_class(const LintSource& source, const cup_syntax::Class& type, const Flag& flag) {
        for (const cup_syntax::Function& method : type.functions) {
            if (method.body && has_logic(source, *method.body))
                flag(method.name_at, method_text(type.name, method.name));
        }
        for (const cup_syntax::Class& inner : type.classes) check_class(source, inner, flag);
    }

    static std::string method_text(const std::string& type, const std::string& name) {
        return "Method `" + type + "::" + name + "` has logic, and `" + type + "` is not a primitive";
    }

    static bool is_primitive(const LintSource& source, const std::string& name) {
        return std::ranges::any_of(primitives_in(source),
                                   [&](const Primitive& one) { return one.type->name == name; });
    }

    static bool has_logic(const LintSource& source, cup_syntax::Range range) {
        constexpr std::array<std::string_view, 6> words{"if", "switch", "for", "while", "do", "goto"};
        for (std::size_t i = range.first; i < range.last; ++i) {
            if (source.code.at(i).is_word() &&
                std::ranges::find(words, source.code.at(i).text) != words.end())
                return true;
        }
        return false;
    }
};

}  // namespace cup_lint
