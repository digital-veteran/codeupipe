// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <cstddef>
#include <set>
#include <string_view>

#include "cup_compile/source_file.hpp"

namespace cup_compile {

/// Says if code in range can declare name: "double rate = 1", "a = 1, rate = 2", "[key, n]", or a parameter.
/// It reads the shape only, so it can say yes for a use such as "a * rate". It does not miss a declaration.
// cup: allow-plain shared by the Filters: a name of a function hides the same name of the file
inline bool declares(const SourceFile& file, cup_syntax::Range range, std::string_view name) {
    static const std::set<std::string_view> not_types{"return", "else",      "case", "throw", "new",
                                                      "delete", "co_return", "not",  "and",   "or"};
    const auto at = [&](std::size_t i) { return file.code.at(i); };
    const auto pair = [&](std::size_t i) { return file.code.pairs.at(i); };
    for (std::size_t i = range.first + 1; i < range.last; ++i) {
        if (!at(i).is(name) || !at(i).is_word()) continue;
        const auto before = at(i - 1), after = at(i + 1);
        const bool ends = after.is("=") || after.is(";") || after.is("{") || after.is("(") || after.is(":") ||
                          after.is(",") || after.is(")") || after.is("[") || after.is("]");
        if (!ends) continue;
        if (before.is_word() && !not_types.contains(before.text)) return true;
        if (before.is(">") || before.is("&") || before.is("&&") || before.is("*")) return true;
        if (!before.is(",") && !before.is("[")) continue;
        // To the start of the list: "auto [key, n]" and "int a = 1, rate = 2" declare, and "f(a, rate)" does
        // not.
        std::size_t start = i - 1;
        while (start > 0 && start >= range.first) {
            const auto one = at(start);
            if (one.is(")") || one.is("}") || one.is("]")) {
                start = pair(start) - 1;
            } else if (one.is("(") || one.is("[") || one.is("{") || one.is(";")) {
                break;
            } else {
                --start;
            }
        }
        if (at(start).is("[") && start >= 1) {
            if (at(start - 1).is("auto") || at(start - 1).is("&") || at(start - 1).is("&&")) return true;
            continue;
        }
        const auto second = at(start + 2);
        const bool typed = at(start + 1).is_word() && (second.is_word() || second.is("::") ||
                                                       second.is("<") || second.is("&") || second.is("*"));
        if (before.is(",") && typed) return true;
    }
    return false;
}

}  // namespace cup_compile
