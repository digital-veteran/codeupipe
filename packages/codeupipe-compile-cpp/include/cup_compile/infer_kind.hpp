// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <functional>
#include <optional>
#include <set>
#include <string>
#include <string_view>
#include <vector>

#include "cup_compile/keys.hpp"
#include "cup_compile/locals.hpp"
#include "cup_compile/source_file.hpp"
#include "cup_compile/source_index.hpp"
#include "cup_syntax/scanner.hpp"

namespace cup_compile {

/// Says which type an expression has, from its shape: a number, a bool, a text, or nothing when the shape
/// does not show it. Nothing is always safe: the key then keeps a Value, as in the Payload.
class InferKind {
 public:
    using Range = cup_syntax::Range;
    using Kind = std::optional<KeyKind>;

    InferKind(const SourceFile& file, const cup_syntax::Class& type, const cup_syntax::Function& function,
              const SourceIndex& index)
        : file_(file), type_(type), function_(function), index_(index) {}

    // cup: allow-plain used by the rewriter of a step
    Kind of(Range range, int depth = 0) const {
        if (range.empty() || depth > 12) return std::nullopt;
        while (at(range.first).is("(") && pair(range.first) + 1 == range.last)
            range = {range.first + 1, range.last - 1};
        if (range.empty()) return std::nullopt;
        if (const auto cast = casted(range)) return *cast;
        const Shape shape = shape_of(range);
        if (shape.unknown) return std::nullopt;
        if (shape.question != 0)
            return same(of({shape.question + 1, shape.colon}, depth + 1),
                        of({shape.colon + 1, range.last}, depth + 1));
        if (shape.boolean) return KeyKind::boolean;
        if (!shape.arithmetic.empty()) return sum(range, shape.arithmetic, depth);
        if (at(range.first).is("!")) return KeyKind::boolean;
        if (at(range.first).is("-") || at(range.first).is("+")) {
            const Kind rest = of({range.first + 1, range.last}, depth + 1);
            return rest == KeyKind::number ? rest : std::nullopt;
        }
        return primary(range, depth);
    }

    /// The type that words such as "const double" or "std::string" name.
    // cup: allow-plain used by the rewriter of a step
    Kind of_type(const SourceFile& file, Range range) const {
        static const std::set<std::string_view> skipped{"const", "constexpr", "static", "inline",
                                                        "std",   "::",        "&"};
        static const std::set<std::string_view> numbers{
            "double", "float",   "int",     "long",    "short",   "unsigned", "signed",   "size_t",
            "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t", "uint64_t"};
        Kind found;
        for (std::size_t i = range.first; i < range.last; ++i) {
            const std::string_view word = file.code.at(i).text;
            if (skipped.contains(word)) continue;
            const Kind one = numbers.contains(word)                      ? Kind(KeyKind::number)
                             : word == "bool"                            ? Kind(KeyKind::boolean)
                             : word == "string" || word == "string_view" ? Kind(KeyKind::string)
                                                                         : std::nullopt;
            if (!one || (found && (found != one || one != KeyKind::number))) return std::nullopt;
            found = one;
        }
        return found;
    }

 private:
    struct Shape {
        bool unknown = false;
        bool boolean = false;
        std::size_t question = 0;
        std::size_t colon = 0;
        std::vector<std::size_t> arithmetic;
    };

    const cup_syntax::Token& at(std::size_t i) const { return file_.code.at(i); }
    std::size_t pair(std::size_t i) const { return file_.code.pairs.at(i); }
    static Kind same(Kind a, Kind b) { return a == b ? a : std::nullopt; }

    // static_cast<double>(..), whole.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    std::optional<Kind> casted(Range range) const {
        if (!at(range.first).is("static_cast")) return std::nullopt;
        const std::size_t open = cup_syntax::Scanner(file_.code).after_angles(range.first + 1);
        if (!at(open).is("(") || pair(open) + 1 != range.last) return std::nullopt;
        return of_type(file_, {range.first + 2, open - 1});
    }

    // The operators outside of brackets.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    Shape shape_of(Range range) const {
        static const std::set<std::string_view> tests{"==", "!=", "<=", ">=", "<", ">", "&&", "||"};
        static const std::set<std::string_view> others{"<<", "|",  "&",  "^",  "<=>", "=", ",",
                                                       "+=", "-=", "*=", "/=", "%=",  "[", ";"};
        Shape shape;
        const cup_syntax::Scanner scanner(file_.code);
        for (std::size_t i = range.first; i < range.last; ++i) {
            const cup_syntax::Token& token = at(i);
            if (token.is("<") && i > range.first && at(i - 1).is_word()) {
                // "std::max<double>(a, b)": a template list, when "(", "{" or "::" follows.
                const std::size_t after = scanner.after_angles(i);
                if (after > i && (at(after).is("(") || at(after).is("{") || at(after).is("::"))) {
                    i = after - 1;
                    continue;
                }
            }
            if (token.is("(") || token.is("{")) {
                i = pair(i);
                continue;
            }
            const bool operand =
                i > range.first && (at(i - 1).kind != cup_syntax::Kind::symbol || at(i - 1).is(")") ||
                                    at(i - 1).is("]") || at(i - 1).is("}"));
            if (token.is("?") && shape.question == 0) shape.question = i;
            if (token.is(":") && shape.question != 0 && shape.colon == 0) shape.colon = i;
            if (token.is("?") && shape.question != i) shape.unknown = true;
            if (tests.contains(token.text) && token.kind == cup_syntax::Kind::symbol) shape.boolean = true;
            if (others.contains(token.text) && token.kind == cup_syntax::Kind::symbol) shape.unknown = true;
            const bool sign =
                token.is("+") || token.is("-") || token.is("*") || token.is("/") || token.is("%");
            if (sign && operand) shape.arithmetic.push_back(i);
            if (token.is("*") && !operand) shape.unknown = true;
        }
        return shape;
    }

    // Numbers give a number. Texts that are joined with "+" give a text.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    Kind sum(Range range, const std::vector<std::size_t>& operators, int depth) const {
        Kind found;
        std::size_t start = range.first;
        for (std::size_t n = 0; n <= operators.size(); ++n) {
            const std::size_t end = n < operators.size() ? operators[n] : range.last;
            const Kind one = of({start, end}, depth + 1);
            if (!one || (n > 0 && one != found)) return std::nullopt;
            if (one == KeyKind::string && n < operators.size() && !at(end).is("+")) return std::nullopt;
            found = one;
            start = end + 1;
        }
        return found == KeyKind::boolean ? std::nullopt : found;
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    Kind primary(Range range, int depth) const {
        const cup_syntax::Token& first = at(range.first);
        if (range.last == range.first + 1) {
            if (first.kind == cup_syntax::Kind::number) return KeyKind::number;
            if (first.kind == cup_syntax::Kind::string) return KeyKind::string;
            if (first.is("true") || first.is("false")) return KeyKind::boolean;
            return first.is_word() ? named(first.text, depth) : std::nullopt;
        }
        if (first.is("this") && range.last == range.first + 3) return member(at(range.last - 1).text);
        // A name with its namespace: shop::kRate.
        if (at(range.last - 1).is_word() && at(range.last - 2).is("::"))
            return constant(at(range.last - 1).text);
        const std::size_t last = range.last - 1;
        if (!at(last).is(")") && !at(last).is("}")) return std::nullopt;
        std::size_t open = pair(last), name = open - 1;
        if (open <= range.first) return std::nullopt;
        // "std::max<double>(..)": to the name before the "<".
        if (at(name).is(">")) {
            while (name > range.first && !at(name).is("<")) --name;
            --name;
        }
        const std::string_view called = at(name).text;
        if (name > range.first && (at(name - 1).is(".") || at(name - 1).is("->"))) return of_method(called);
        static const std::set<std::string_view> math{
            "round", "floor", "ceil", "trunc", "fabs", "sqrt", "cbrt", "pow",    "exp",    "log",
            "log2",  "log10", "fmod", "hypot", "sin",  "cos",  "tan",  "lround", "llround"};
        if (const auto declared = of_function(called)) return *declared;
        if (math.contains(called)) return KeyKind::number;
        if (called == "to_string" || called == "string") return KeyKind::string;
        if (called == "double" || called == "int" || called == "float") return KeyKind::number;
        if (called == "bool") return KeyKind::boolean;
        if (called == "min" || called == "max" || called == "abs" || called == "clamp") {
            Kind found;
            for (Range part : cup_syntax::Scanner(file_.code).split({open + 1, last})) {
                if (of(part, depth + 1) != KeyKind::number) return std::nullopt;
                found = KeyKind::number;
            }
            return found;
        }
        return std::nullopt;
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    Kind of_method(std::string_view name) const {
        const Kind found = of_standard_method(name);
        // A type of the files can have a method with the same name, that gives another type.
        bool same = true;
        index_.each_method([&](const SourceFile& file, const cup_syntax::Function& method) {
            if (method.name == name)
                same = same && of_type(file, {method.all.first, method.name_at}) == found;
        });
        for (std::size_t i = function_.body->first; i < function_.body->last; ++i) {
            same = same && !at(i).is("struct") && !at(i).is("class");
        }
        return same ? found : std::nullopt;
    }

    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    static Kind of_standard_method(std::string_view name) {
        if (name == "as_number" || name == "number_or" || name == "size" || name == "length")
            return KeyKind::number;
        if (name == "as_string" || name == "string_or" || name == "substr") return KeyKind::string;
        static const std::set<std::string_view> tests{
            "as_bool", "bool_or", "has",       "empty",     "contains", "starts_with", "ends_with",
            "is_null", "is_bool", "is_number", "is_string", "is_list",  "is_map"};
        return tests.contains(name) ? Kind(KeyKind::boolean) : std::nullopt;
    }

    // The type that a method of the class, or a function of the files, gives. No value when there is none
    // with that name, and nothing when two of them give two types. cup: allow-plain part of TypeKeysFilter:
    // the type of an expression
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    std::optional<Kind> of_function(std::string_view name) const {
        std::optional<Kind> found;
        const auto add = [&](Kind one) { found = !found || *found == one ? one : Kind(); };
        for (const cup_syntax::Function& method : type_.functions) {
            if (method.name == name) add(of_type(file_, {method.all.first, method.name_at}));
        }
        if (found) return found;
        for (const SourceIndex::Unit& unit : index_.find_units(std::string(name))) {
            Kind one;
            for (const cup_syntax::Function& function : unit.file->declarations.functions) {
                if (function.all.first == unit.all.first)
                    one = of_type(*unit.file, {function.all.first, function.name_at});
            }
            add(one);
        }
        return found;
    }

    // The type of a name: a local, a parameter, a member, or a constant of the files. A name that the
    // function declares two times has no type that is known.
    // cup: allow-plain part of TypeKeysFilter: the type of an expression
    Kind named(std::string_view name, int depth) const {
        Kind found;
        int count = 0;
        for (std::size_t i = function_.body->first; i < function_.body->last; ++i) {
            if (at(i).text != name || i == function_.body->first) continue;
            const cup_syntax::Token &before = at(i - 1), &after = at(i + 1);
            const bool typed =
                (before.is_word() && !before.is("return") && !before.is("else") && !before.is("case")) ||
                before.is(">") || (before.is("&") && !at(i - 2).is(")"));
            const bool ends = after.is("=") || after.is(";") || after.is("{") || after.is("(") ||
                              after.is(":") || after.is(",") || after.is(")");
            if (!typed || !ends) continue;
            std::size_t start = i;
            while (start > function_.body->first && !starts_after(start - 1)) --start;
            ++count;
            found = of_type(file_, {start, i});
            bool automatic = false;
            for (std::size_t n = start; n < i; ++n) automatic = automatic || at(n).is("auto");
            if (automatic && after.is("=")) {
                std::size_t end = i + 2;
                while (end < function_.body->last && !at(end).is(";")) {
                    end = at(end).is("(") || at(end).is("{") || at(end).is("[") ? pair(end) + 1 : end + 1;
                }
                found = of({i + 2, end}, depth + 1);
            }
        }
        const auto parameter = std::ranges::find(function_.parameters, name, &cup_syntax::Parameter::name);
        const auto field = std::ranges::find(type_.variables, name, &cup_syntax::Variable::name);
        const bool outside = parameter != function_.parameters.end() || field != type_.variables.end() ||
                             index_.find_variable(std::string(name));
        // A local can be of another block than the use, which then has the one from outside.
        if (count > 0) return count == 1 && !outside ? found : std::nullopt;
        if (declares(file_, *function_.body, name)) return std::nullopt;
        if (parameter != function_.parameters.end()) return of_type(file_, parameter->type);
        return field != type_.variables.end() ? member(name) : constant(name);
    }

    Kind member(std::string_view name) const {
        const auto found = std::ranges::find(type_.variables, name, &cup_syntax::Variable::name);
        return found != type_.variables.end() ? of_type(file_, found->type) : std::nullopt;
    }

    Kind constant(std::string_view name) const {
        const auto found = index_.find_variable(std::string(name));
        return found ? of_type(*found->file, found->variable->type) : std::nullopt;
    }

    bool starts_after(std::size_t i) const {
        return at(i).is(";") || at(i).is("{") || at(i).is("}") || at(i).is("(") || at(i).is(")") ||
               at(i).is(",");
    }

    const SourceFile& file_;
    const cup_syntax::Class& type_;
    const cup_syntax::Function& function_;
    const SourceIndex& index_;
};

}  // namespace cup_compile
