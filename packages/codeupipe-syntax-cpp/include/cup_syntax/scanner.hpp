// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <initializer_list>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "cup_syntax/declarations.hpp"
#include "cup_syntax/token.hpp"

namespace cup_syntax {

/// Finds the declarations in the tokens of a file.
///
/// It reads the shape of the code, not its meaning: it knows no types and expands no macros. It is for the
/// tools of codeupipe, which look for classes, their methods and their members.
class Scanner {
 public:
    explicit Scanner(const Source& source) : source_(source) {}

    /// The declarations of the file.
    Declarations file() {
        Declarations found;
        scope({0, source_.tokens.size() - 1}, found);
        return found;
    }

    /// The classes that are declared somewhere in a range, such as the body of a function.
    std::vector<Class> classes_in(Range range) const {
        std::vector<Class> found;
        for (std::size_t i = range.first; i < range.last; ++i) {
            if (!at(i).is("class") && !at(i).is("struct")) continue;
            if (const auto end = class_end(i)) {
                found.push_back(class_at(i, i, *end));
                i = *end - 1;
            }
        }
        return found;
    }

    /// The index after the ">" that closes the "<" at index, or index when it is not a template list.
    std::size_t after_angles(std::size_t index) const {
        int depth = 0;
        for (std::size_t i = index; i < source_.tokens.size(); ++i) {
            const Token& token = at(i);
            if (token.is("<")) ++depth;
            if (token.is(">") && --depth == 0) return i + 1;
            if (token.is("(") || token.is("[") || token.is("{")) i = source_.pairs.at(i);
            if (token.is(";") || token.is(")") || token.is("}") || token.is("]") || token.is("&&") ||
                token.is("||") || token.kind == Kind::end) {
                return index;
            }
        }
        return index;
    }

    /// The parts of a range between its commas, without those inside of brackets or template lists.
    std::vector<Range> split(Range range) const {
        std::vector<Range> parts;
        std::size_t start = range.first;
        for (std::size_t i = range.first; i < range.last; ++i) {
            if (at(i).is("<") && i > range.first && at(i - 1).is_word()) {
                const std::size_t after = after_angles(i);
                if (after > i && after <= range.last) i = after - 1;
            } else if (at(i).is("(") || at(i).is("[") || at(i).is("{")) {
                i = source_.pairs.at(i);
            } else if (at(i).is(",")) {
                parts.push_back({start, i});
                start = i + 1;
            }
        }
        if (start < range.last) parts.push_back({start, range.last});
        return parts;
    }

 private:
    const Token& at(std::size_t index) const { return source_.at(index); }

    bool any(std::size_t index, std::initializer_list<std::string_view> words) const {
        for (std::string_view word : words) {
            if (at(index).is(word)) return true;
        }
        return false;
    }

    // The index after the next ";" that is not in a bracket.
    std::size_t after_semicolon(std::size_t i, std::size_t last) const {
        for (; i < last; ++i) {
            if (at(i).is(";")) return i + 1;
            if (at(i).is("(") || at(i).is("[") || at(i).is("{")) i = source_.pairs.at(i);
        }
        return last;
    }

    std::size_t after_attributes(std::size_t i) const {
        while (true) {
            if (at(i).is("[") && at(i + 1).is("[")) {
                i = source_.pairs.at(i) + 1;
            } else if (any(i, {"alignas", "__attribute__", "__declspec"}) && at(i + 1).is("(")) {
                i = source_.pairs.at(i + 1) + 1;
            } else {
                return i;
            }
        }
    }

    // After "template <...>" and "requires ...", more than one time.
    std::size_t after_templates(std::size_t i) const {
        while (at(i).is("template") && at(i + 1).is("<")) i = after_angles(i + 1);
        while (at(i).is("requires") || at(i).is("&&") || at(i).is("||")) {
            ++i;
            if (at(i).is("(")) {
                i = source_.pairs.at(i) + 1;
                continue;
            }
            while (at(i).is_word() || at(i).is("::")) {
                const bool name = at(i).is_word();
                ++i;
                if (name && at(i).is("<")) i = after_angles(i);
                if (name && !at(i).is("::")) break;
            }
        }
        return i;
    }

    void scope(Range range, Declarations& found) {
        for (std::size_t i = range.first; i < range.last;) {
            if (at(i).is(";")) {
                ++i;
            } else if (at(i).is("namespace") || (at(i).is("inline") && at(i + 1).is("namespace"))) {
                std::size_t open = i;
                while (open < range.last && !any(open, {"{", ";"})) {
                    if (at(open).is_word() && !any(open, {"namespace", "inline"})) {
                        found.namespaces.emplace_back(at(open).text);
                    }
                    ++open;
                }
                if (at(open).is("{")) {
                    scope({open + 1, source_.pairs.at(open)}, found);
                    open = source_.pairs.at(open);
                }
                i = open + 1;
            } else if (at(i).is("extern") && at(i + 1).kind == Kind::string && at(i + 2).is("{")) {
                scope({i + 3, source_.pairs.at(i + 2)}, found);
                i = source_.pairs.at(i + 2) + 1;
            } else {
                i = declaration(i, range.last, "", found.classes, found.functions, found.variables,
                                &found.others);
            }
        }
    }

    // One declaration that starts at first. It gives the index after it.
    std::size_t declaration(std::size_t first, std::size_t last, std::string_view owner,
                            std::vector<Class>& classes, std::vector<Function>& functions,
                            std::vector<Variable>& variables, std::vector<Other>* others) const {
        std::size_t i = after_attributes(after_templates(first));
        const auto other = [&](std::string name) {
            const std::size_t end = after_semicolon(i, last);
            if (others) others->push_back({std::move(name), {first, end}});
            return end;
        };
        if (any(i, {"using", "typedef", "static_assert", "friend", "concept", "enum"})) {
            std::size_t name = i + 1;
            if (at(i).is("using") && !at(i + 1).is("namespace")) {
                const std::size_t end = after_semicolon(i, last);
                if (!at(i + 2).is("=")) name = end - 2;
            } else if (at(i).is("typedef")) {
                name = after_semicolon(i, last) - 2;
            } else if (at(i).is("enum")) {
                if (any(name, {"class", "struct"})) ++name;
            } else if (!at(i).is("concept")) {
                return other("");
            }
            return other(at(i + 1).is("namespace") ? "" : std::string(at(name).text));
        }
        if (any(i, {"class", "struct", "union"})) {
            if (const auto end = class_end(i)) {
                classes.push_back(class_at(first, i, *end));
                return *end;
            }
            // "struct Order;" is a promise of a class.
            if (at(i + 2).is(";")) return i + 3;
        }
        return function_or_variable(first, i, last, owner, functions, variables);
    }

    // The index after a class with a body, or nothing for another use of the word.
    std::optional<std::size_t> class_end(std::size_t keyword) const {
        std::size_t i = after_attributes(keyword + 1);
        if (!at(i).is_word() && !at(i).is("{")) return std::nullopt;
        while (at(i).is_word() || at(i).is("::") || at(i).is("<"))
            i = at(i).is("<") ? after_angles_or_next(i) : i + 1;
        if (at(i).is(":")) {
            while (!any(i, {"{", ";"}) && at(i).kind != Kind::end)
                i = at(i).is("<") ? after_angles_or_next(i) : i + 1;
        }
        if (!at(i).is("{")) return std::nullopt;
        std::size_t end = source_.pairs.at(i) + 1;
        while (!at(end).is(";") && at(end).kind != Kind::end) ++end;
        return end + 1;
    }

    std::size_t after_angles_or_next(std::size_t i) const {
        const std::size_t after = after_angles(i);
        return after == i ? i + 1 : after;
    }

    Class class_at(std::size_t first, std::size_t keyword, std::size_t end) const {
        Class out;
        out.is_template = at(first).is("template");
        std::size_t i = after_attributes(keyword + 1);
        out.name_at = i;
        if (at(i).is_word()) out.name = at(i).text;
        while (!any(i, {"{", ":"})) i = at(i).is("<") ? after_angles_or_next(i) : i + 1;
        if (at(i).is(":")) {
            const std::size_t colon = i;
            while (!at(i).is("{")) i = at(i).is("<") ? after_angles_or_next(i) : i + 1;
            out.base_clause = {colon, i};
            for (Range base : split({colon + 1, i})) {
                while (any(base.first, {"public", "private", "protected", "virtual"})) ++base.first;
                out.bases.push_back(line_of(source_, base));
            }
        }
        out.body = {i + 1, source_.pairs.at(i)};
        out.all = {first, end};
        for (std::size_t m = out.body.first; m < out.body.last;) {
            if (any(m, {"public", "private", "protected"}) && at(m + 1).is(":")) {
                m += 2;
            } else if (at(m).is(";")) {
                ++m;
            } else {
                m = declaration(m, out.body.last, out.name, out.classes, out.functions, out.variables,
                                nullptr);
            }
        }
        return out;
    }

    std::vector<Parameter> parameters(Range range) const {
        std::vector<Parameter> out;
        for (Range part : split(range)) {
            Parameter one;
            std::size_t end = part.first;
            while (end < part.last && !at(end).is("=")) {
                end = at(end).is("<")   ? after_angles_or_next(end)
                      : at(end).is("(") ? source_.pairs.at(end) + 1
                                        : end + 1;
            }
            if (end < part.last) one.value = {end + 1, part.last};
            // The last word is the name, unless the type ends with it: "int", "const Payload&".
            const std::size_t name = end - 1;
            const bool named =
                end > part.first + 1 && at(name).is_word() && !at(name - 1).is("::") &&
                !any(name, {"const", "int", "double", "bool", "char", "long", "float", "auto"}) &&
                !(at(name - 1).is("const") && name - 1 == part.first);
            if (named) {
                one.name = at(name).text;
                one.name_at = name;
                end = name;
            }
            one.type = {part.first, end};
            out.push_back(one);
        }
        return out;
    }

    std::size_t function_or_variable(std::size_t first, std::size_t i, std::size_t last,
                                     std::string_view owner, std::vector<Function>& functions,
                                     std::vector<Variable>& variables) const {
        // To the first "(" after a name, or to what ends the name of a variable.
        std::size_t name = i;
        for (; i < last; ++i) {
            if (any(i, {"decltype", "explicit", "noexcept", "alignas"}) && at(i + 1).is("(")) {
                i = source_.pairs.at(i + 1);
                continue;
            }
            if (at(i).is("operator")) {
                name = i;
                ++i;
                if (at(i).is("(") && at(i + 1).is(")")) i += 2;
                while (i < last && !at(i).is("(")) ++i;
                break;
            }
            if (any(i, {"(", "=", "{", ";", ",", "[", ":"})) {
                if (at(i).is("[") && at(i + 1).is("[")) {
                    i = source_.pairs.at(i);
                    continue;
                }
                break;
            }
            if (at(i).is("<")) {
                i = after_angles_or_next(i) - 1;
                continue;
            }
            if (at(i).is_word()) name = i;
        }
        if (i >= last) return last;
        if (at(i).is("(") && i > first) return function(first, name, i, last, owner, functions);
        if (at(i).is("(")) return after_semicolon(i, last);

        const std::size_t end = after_semicolon(i, last);
        Variable out;
        out.name = at(name).text;
        out.name_at = name;
        out.all = {first, end};
        out.type = {first, name};
        if (at(i).is("[")) i = source_.pairs.at(i) + 1;
        if (at(i).is("=")) out.value = {i + 1, end - 1};
        if (at(i).is("{")) out.value = {i + 1, source_.pairs.at(i)};
        if (at(name).is_word()) variables.push_back(out);
        return end;
    }

    std::size_t function(std::size_t first, std::size_t name, std::size_t open, std::size_t last,
                         std::string_view owner, std::vector<Function>& functions) const {
        Function out;
        out.name_at = name;
        out.name = at(name).is("operator") ? line_of(source_, {name, open}) : std::string(at(name).text);
        if (name > first && at(name - 1).is("~")) out.name = "~" + out.name;
        out.owner = owner;
        if (name >= first + 2 && at(name - 1).is("::") && at(name - 2).is_word())
            out.owner = at(name - 2).text;
        out.parameters = parameters({open + 1, source_.pairs.at(open)});
        std::size_t i = source_.pairs.at(open) + 1;
        const std::size_t after = i;
        while (i < last && !any(i, {"{", ";", ":", "="})) i = at(i).is("(") ? source_.pairs.at(i) + 1 : i + 1;
        out.qualifiers = {after, i};
        if (at(i).is(":")) {
            ++i;
            while (i < last && at(i).is_word()) {
                const std::size_t entry = i;
                while (i < last && !any(i, {"(", "{"})) i = at(i).is("<") ? after_angles_or_next(i) : i + 1;
                if (i >= last) break;
                out.initializers.push_back({line_of(source_, {entry, i}), {i + 1, source_.pairs.at(i)}});
                i = source_.pairs.at(i) + 1;
                if (at(i).is("...")) ++i;
                if (!at(i).is(",")) break;
                ++i;
            }
        }
        std::size_t end = i;
        if (at(i).is("{")) {
            out.body = Range{i + 1, source_.pairs.at(i)};
            end = source_.pairs.at(i) + 1;
        } else {
            end = after_semicolon(i, last);
        }
        out.all = {first, end};
        functions.push_back(out);
        return end;
    }

    const Source& source_;
};

}  // namespace cup_syntax
