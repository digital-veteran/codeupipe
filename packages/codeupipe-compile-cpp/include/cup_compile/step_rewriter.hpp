// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <cctype>
#include <map>
#include <optional>
#include <set>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "cup_compile/infer_kind.hpp"
#include "cup_compile/keys.hpp"
#include "cup_compile/literals.hpp"
#include "cup_compile/locals.hpp"
#include "cup_compile/plan.hpp"
#include "cup_compile/refusal.hpp"
#include "cup_compile/source_index.hpp"
#include "cup_syntax/scanner.hpp"
#include "cup_syntax/tokenizer.hpp"

namespace cup_compile {

/// What the steps use, of the parts that a module can have.
struct Uses {
    bool value = false;
    bool map = false;
    bool merge = false;
    std::set<std::string> includes;
    /// The constants, functions and types that the steps use, each after those that it uses.
    std::vector<std::string> helpers;
    std::set<std::string> helper_names;
};

/// Writes a step as a class of the module: the same class, on the struct in place of the Payload.
///
/// The class keeps its members, its constructor and its code. Only what it does with the Payload changes:
/// each payload.get("price") becomes the field, payload.price. Each other use of the Payload is refused, so
/// no use can go by unseen. The rewriter runs two times: the first run finds the types of the keys, the
/// second writes the code.
class StepRewriter {
 public:
    StepRewriter(const SourceIndex& index, Keys& keys, Uses& uses, std::string data)
        : index_(index), keys_(keys), uses_(uses), data_(std::move(data)) {}

    // cup: allow-plain used by the Filters that type the keys and write the steps
    std::string rewrite(const StepUse& use, const std::string& name) {
        file_ = use.file.get();
        type_ = use.type;
        edits_.clear();
        settings_ = settings_of(use);
        const bool hook = SourceIndex::role_of(*type_) == "Hook";
        if (type_->bases.size() != 1)
            refuse(type_->base_clause.first, "a step with another base class is not compiled");
        replace({type_->base_clause.first, type_->base_clause.last}, hook ? ": Observer" : "");
        for (const cup_syntax::Variable& member : type_->variables) {
            if (has_word(member.type, "mutable")) {
                refuse(member.name_at,
                       "a step does not change its settings. Keep what a run changes in the Payload");
            }
            if (shares(member.type)) {
                refuse(member.name_at,
                       "a step with a pointer can change what it points to. Keep the value itself, or keep "
                       "what a "
                       "run changes in the Payload");
            }
        }
        if (const std::size_t kept = SourceIndex::static_in(*file_, *type_)) {
            refuse(kept, "a step that keeps a value between runs is not compiled. Keep it in the Payload");
        }
        for (const cup_syntax::Function& method : type_->functions) rewrite_method(method, hook);
        names(name);
        uses_.includes.insert(use.file->code.path);
        return rendered(use.type->all);
    }

    /// The code of an argument of a step, with the constants that it uses.
    std::string argument(const std::string& code) {
        auto file = std::make_shared<SourceFile>();
        file->code = cup_syntax::Tokenizer::read("(an argument)", code);
        return unit_text(*file, {0, file->code.tokens.size() - 1});
    }

 private:
    using Range = cup_syntax::Range;
    using Token = cup_syntax::Token;

    struct Edit {
        std::size_t from;
        std::size_t to;
        std::string text;
        Range tokens;
    };

    const Token& at(std::size_t i) const { return file_->code.at(i); }
    std::size_t pair(std::size_t i) const { return file_->code.pairs.at(i); }
    std::vector<Range> split(Range range) const { return cup_syntax::Scanner(file_->code).split(range); }

    [[noreturn]] void refuse(std::size_t token, const std::string& message) const {
        throw Refusal(*file_, token, message);
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    bool has_word(Range range, std::string_view word) const {
        for (std::size_t i = range.first; i < range.last; ++i) {
            if (at(i).is(word)) return true;
        }
        return false;
    }

    // A const step can still write through such a member. "const char*" is a text.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    bool shares(Range type) const {
        for (const char* word : {"shared_ptr", "unique_ptr", "weak_ptr", "reference_wrapper", "&"}) {
            if (has_word(type, word)) return true;
        }
        return has_word(type, "*") && !has_word(type, "const") && !has_word(type, "constexpr");
    }

    // The tokens of range become text.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    void replace(Range range, std::string text) {
        if (range.empty()) return;
        edits_.push_back({at(range.first).offset, at(range.last - 1).end(), std::move(text), range});
    }

    bool edited(std::size_t token) const {
        return std::ranges::any_of(edits_, [&](const Edit& edit) { return edit.tokens.has(token); });
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::string rendered(Range all) {
        std::ranges::stable_sort(edits_, {}, &Edit::from);
        std::string out;
        std::size_t offset = at(all.first).offset;
        for (const Edit& edit : edits_) {
            out += file_->code.slice(offset, edit.from);
            // A part that goes away takes one of the spaces around it with it.
            const bool gone = edit.text.empty() && out.ends_with(' ');
            out += edit.text;
            offset = edit.to;
            const std::size_t end = gone ? offset + 1 : at(edit.tokens.last).offset;
            const bool opens = edit.text.ends_with(' ') || edit.text.ends_with('(');
            while ((gone || opens) && offset < end &&
                   std::isspace(static_cast<unsigned char>(file_->code.slice(offset, offset + 1)[0]))) {
                ++offset;
            }
        }
        return out + std::string(file_->code.slice(offset, at(all.last - 1).end()));
    }

    // The settings of a step that are text: the members that a key can be.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::map<std::string, std::string> settings_of(const StepUse& use) const {
        std::map<std::string, std::string> found;
        // A name of the class hides a constant with that name.
        const auto own = [&](const std::string& code) {
            return std::ranges::any_of(type_->variables, [&](const auto& one) { return one.name == code; });
        };
        for (const cup_syntax::Variable& member : type_->variables) {
            const std::string code = cup_syntax::code_of(file_->code, member.value);
            if (const auto text = own(code) ? std::nullopt : text_in(code)) found[member.name] = *text;
        }
        const cup_syntax::Function* made = nullptr;
        for (const cup_syntax::Function& one : type_->functions) {
            if (one.name != type_->name || one.parameters.size() < use.arguments.size()) continue;
            const bool enough =
                std::ranges::all_of(one.parameters, [&, n = std::size_t{0}](const auto& parameter) mutable {
                    return ++n <= use.arguments.size() || !parameter.value.empty();
                });
            if (!enough) continue;
            if (made != nullptr)
                refuse(one.name_at, "a step with two constructors for the same settings is not compiled");
            made = &one;
        }
        if (made == nullptr) {
            if (use.arguments.empty()) return found;
            throw Refusal(*use.made_in, use.made_at,
                          "no constructor of `" + type_->name + "` takes these settings");
        }
        std::map<std::string, std::string> given;
        for (std::size_t i = 0; i < made->parameters.size(); ++i) {
            const auto& parameter = made->parameters[i];
            const auto text =
                text_in(i < use.arguments.size() ? use.arguments[i]
                                                 : cup_syntax::code_of(file_->code, parameter.value));
            if (text) given[parameter.name] = *text;
        }
        for (const auto& one : made->initializers) {
            Range value = one.value;
            if (at(value.first).is("std") && at(value.first + 1).is("::")) value.first += 2;
            if (at(value.first).is("move") && at(value.first + 1).is("(") &&
                pair(value.first + 1) + 1 == value.last)
                value = {value.first + 2, value.last - 1};
            found.erase(one.name);
            const std::string code = cup_syntax::code_of(file_->code, value);
            const auto parameter = given.find(code);
            const bool hidden = own(code) || std::ranges::any_of(made->parameters, [&](const auto& p) {
                                    return p.name == code;
                                });
            if (parameter != given.end()) {
                found[one.name] = parameter->second;
            } else if (const auto text = hidden ? std::nullopt : text_in(code)) {
                found[one.name] = *text;
            }
        }
        // A member that the body of the constructor names can have another value.
        for (std::size_t i = made->body ? made->body->first : 0; made->body && i < made->body->last; ++i) {
            found.erase(std::string(at(i).text));
        }
        return found;
    }

    // The text of "qty", std::string("qty") or a constant that is a text.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::optional<std::string> text_in(const std::string& code) const {
        if (code.empty()) return std::nullopt;
        const cup_syntax::Source source = cup_syntax::Tokenizer::read("(a setting)", code);
        std::size_t first = 0, last = source.tokens.size() - 1;
        if (source.at(0).is("std") && source.at(2).is("string") && last > 5) {
            first = 4;
            last -= 1;
        }
        if (last == first + 3 && source.at(first).is("(")) first += 1, last -= 1;
        while (last > first + 2 && source.at(first).is_word() && source.at(first + 1).is("::")) first += 2;
        if (last != first + 1) return std::nullopt;
        if (const auto text = text_of(source.at(first))) return text;
        const auto constant = index_.find_variable(std::string(source.at(first).text));
        if (!constant || constant->variable->value.last != constant->variable->value.first + 1)
            return std::nullopt;
        if (!SourceIndex::is_constant(*constant->file, *constant->variable)) return std::nullopt;
        return text_of(constant->file->code.at(constant->variable->value.first));
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    static bool is_payload(const SourceFile& file, Range type) {
        for (std::size_t i = type.first; i < type.last; ++i) {
            if (file.code.at(i).is("Payload")) return true;
        }
        return false;
    }

    // "codeupipe::Payload" in a type becomes the struct.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    void retype(Range type) {
        for (std::size_t i = type.first; i < type.last; ++i) {
            if (!at(i).is("Payload")) continue;
            const bool scoped = i >= type.first + 2 && at(i - 1).is("::") && at(i - 2).is("codeupipe");
            replace({scoped ? i - 2 : i, i + 1}, data_);
        }
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    void rewrite_method(const cup_syntax::Function& method, bool hook) {
        const bool made = method.name == type_->name || method.name[0] == '~';
        if (!method.body && !has_word(method.all, "default") && !has_word(method.all, "delete")) {
            refuse(method.name_at, "the body of `" + method.name + "` is not in its class. Write it there");
        }
        if (!hook) {
            for (std::size_t i = method.qualifiers.first; i < method.qualifiers.last; ++i) {
                if (at(i).is("override") || at(i).is("final")) replace({i, i + 1}, "");
            }
            for (std::size_t i = method.all.first; i < method.name_at; ++i) {
                if (at(i).is("virtual")) replace({i, i + 1}, "");
            }
        }
        std::set<std::string> payloads;
        for (const cup_syntax::Parameter& parameter : method.parameters) {
            if (!is_payload(*file_, parameter.type)) continue;
            retype(parameter.type);
            if (!parameter.name.empty()) payloads.insert(parameter.name);
        }
        if (!method.body) return;
        if (made && !payloads.empty())
            refuse(method.name_at, "a step that is made from a Payload is not compiled");
        method_ = &method;
        payloads_ = payloads;
        for (std::size_t i = method.body->first; i < method.body->last;) i = rewrite_at(i);
    }

    // Rewrites what starts at the token, and gives the index of the next token to look at.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::size_t rewrite_at(std::size_t i) {
        const Token& token = at(i);
        const bool member = at(i - 1).is(".") || at(i - 1).is("->") || at(i - 1).is("::");
        if (!token.is_word() || member || !payloads_.contains(std::string(token.text))) return i + 1;
        const std::string payload(token.text);
        if ((at(i - 1).is_word() && !at(i - 1).is("return") && !at(i - 1).is("else")) || at(i - 1).is(">")) {
            refuse(i, "`" + payload +
                          "` is the name of the Payload and of another value. Give the other one a name of "
                          "its own");
        }
        if (!at(i + 1).is(".") || !at(i + 3).is("(")) {
            if (given_to_method(i)) return i + 1;
            refuse(i,
                   "the Payload is given to other code. Use only get, has, insert, remove, merge, copy and "
                   "to_dict");
        }
        const std::string method(at(i + 2).text);
        const std::size_t open = i + 3, close = pair(open);
        const std::vector<Range> given = split({open + 1, close});
        if (method == "get" && !given.empty()) return get(payload, i, given, close);
        if (method == "has" && given.size() == 1) {
            replace({i, close + 1}, payload + "." + key(given[0]).field + ".has_value()");
            return close + 1;
        }
        if (method == "to_dict" && given.empty()) {
            uses_.value = uses_.map = true;
            replace({i, close + 1}, "cup_to_dict(" + payload + ")");
            return close + 1;
        }
        if (method == "copy" && given.empty()) return copy(payload, i, close);
        if (method != "insert" && method != "remove" && method != "merge") {
            refuse(i + 2, "`" + method +
                              "` of the Payload is not in plain data. Use only get, has, insert, remove, "
                              "merge, copy and to_dict");
        }
        const Token& before = at(i - 1);
        const bool statement = before.is(";") || before.is("{") || before.is("}") || before.is(")") ||
                               before.is("else") || before.is(":");
        if (!at(close + 1).is(";") || !statement) {
            refuse(i, "write one key in each statement, not in a chain or in an expression");
        }
        if (method == "remove" && given.size() == 1) {
            replace({i, close + 1}, payload + "." + key(given[0]).field + ".reset()");
            return close + 1;
        }
        if (method == "insert" && given.size() == 2) {
            write(payload, given[0], given[1], {i, given[1].first}, {close, close + 1});
            return given[1].first;
        }
        if (method == "merge" && given.size() == 1) return merge(payload, i, given[0], close);
        refuse(i, "the arguments of `" + method + "` are not those of the Payload");
    }

    // A method of the class that takes a Payload takes the struct.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    bool given_to_method(std::size_t i) const {
        if (!(at(i - 1).is("(") || at(i - 1).is(",")) || !(at(i + 1).is(")") || at(i + 1).is(",")))
            return false;
        std::size_t open = i;
        while (open > method_->body->first && !at(open).is("("))
            open = at(open).is(")") ? pair(open) - 1 : open - 1;
        for (const cup_syntax::Function& method : type_->functions) {
            if (!at(open - 1).is(method.name) || method.name == type_->name) continue;
            for (const cup_syntax::Parameter& parameter : method.parameters) {
                if (is_payload(*file_, parameter.type)) return true;
            }
        }
        return false;
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    Key& key(Range range) {
        std::string name;
        const auto text = range.last == range.first + 1 ? text_of(at(range.first)) : std::nullopt;
        if (text) {
            name = *text;
        } else {
            const std::size_t last = range.last - 1;
            const bool member = last == range.first + 2 && at(range.first).is("this");
            if (member) range.first = last;
            const std::string_view word = at(range.first).text;
            const bool local = !member && is_local(word);
            const auto setting = local ? settings_.end() : settings_.find(std::string(word));
            const auto constant = text_in(cup_syntax::code_of(file_->code, range));
            if (range.last == range.first + 1 && setting != settings_.end()) {
                name = setting->second;
            } else if (constant && !local && !is_member(word)) {
                name = *constant;
            } else {
                refuse(range.first,
                       "the key is not text in the code. Write the key, or give it to the step as a setting");
            }
        }
        return keys_.at(name);
    }

    // A name of the method hides a member, and each of them hides a constant.
    bool is_local(std::string_view name) const {
        return declares(*file_, *method_->body, name) ||
               std::ranges::any_of(method_->parameters, [&](const auto& one) { return one.name == name; });
    }
    bool is_member(std::string_view name) const {
        return std::ranges::any_of(type_->variables, [&](const auto& one) { return one.name == name; });
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::size_t get(const std::string& payload, std::size_t i, const std::vector<Range>& given,
                    std::size_t close) {
        Key& found = key(given[0]);
        const std::string field = payload + "." + found.field;
        static const std::map<std::string_view, KeyKind> reads{
            {"as_number", KeyKind::number}, {"number_or", KeyKind::number}, {"as_bool", KeyKind::boolean},
            {"bool_or", KeyKind::boolean},  {"as_string", KeyKind::string}, {"string_or", KeyKind::string}};
        const std::string_view accessor =
            at(close + 1).is(".") && at(close + 3).is("(") ? at(close + 2).text : "";
        const auto read = reads.find(accessor);
        const InferKind infer(*file_, *type_, *method_, index_);
        if (given.size() == 1 && accessor == "is_null") {
            const std::size_t end = pair(close + 3);
            replace({i, end + 1},
                    found.typed() ? "(!" + field + ".has_value())" : "cup_get(" + field + ").is_null()");
            uses_.value = uses_.value || !found.typed();
            return end + 1;
        }
        const bool strict = read != reads.end() && accessor.starts_with("as_");
        const bool typed =
            read != reads.end() && (given.size() == 1 || (strict && infer.of(given[1]) == read->second));
        found.seen.insert(typed ? read->second : KeyKind::any);
        if (typed && found.typed()) {
            if (given.size() == 2) {
                // get("qty", 0).as_number()
                replace({i, given[1].first}, field + ".value_or(");
                replace({close + 1, pair(close + 3) + 1}, "");
                return given[1].first;
            }
            if (strict) {
                static const std::map<KeyKind, std::string> says{{KeyKind::number, "a number"},
                                                                 {KeyKind::boolean, "a bool"},
                                                                 {KeyKind::string, "a string"}};
                replace({i, pair(close + 3) + 1},
                        "cup_need(" + field + ", \"" + says.at(read->second) + "\")");
                return pair(close + 3) + 1;
            }
            replace({i, close + 3}, field + ".value_or");
            return close + 3;
        }
        uses_.value = true;
        if (given.size() == 2) {
            replace({i, given[1].first}, "cup_get(" + field + ", ");
            return given[1].first;
        }
        replace({i, close + 1}, "cup_get(" + field + ")");
        return close + 1;
    }

    // "payload.price = value": before holds all that comes before the value, and after all that comes after
    // it.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    void write(const std::string& payload, Range name, Range value, Range before, Range after,
               const std::string& end = "") {
        Key& found = key(name);
        if (at(value.first).is("{"))
            refuse(value.first, "write the type of the value: Value::List{..} or Value::Map{..}");
        const auto kind = InferKind(*file_, *type_, *method_, index_).of(value);
        found.seen.insert(kind.value_or(KeyKind::any));
        if (!found.typed()) uses_.value = true;
        // A size is an integer, and some compilers warn of one that becomes a double.
        const bool size = has_word(value, "size") || has_word(value, "length");
        const bool cast = found.kind() == KeyKind::number && size;
        const std::string open = !found.typed() ? "Value(" : cast ? "static_cast<double>(" : "";
        replace(before, payload + "." + found.field + " = " + open);
        replace(after, (open.empty() ? "" : ")") + end);
    }

    // const codeupipe::Payload draft = payload.copy();
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::size_t copy(const std::string& payload, std::size_t i, std::size_t close) {
        std::size_t start = i - 1;
        const bool kept = at(i - 1).is("=") && at(i - 2).is_word() && at(close + 1).is(";");
        while (kept && start > method_->body->first && !at(start - 1).is(";") && !at(start - 1).is("{") &&
               !at(start - 1).is("}")) {
            --start;
        }
        const bool typed = kept && (has_word({start, i - 2}, "auto") || has_word({start, i - 2}, "Payload"));
        if (!typed) refuse(i, "a copy of the Payload is kept in a name: auto draft = payload.copy();");
        retype({start, i - 2});
        payloads_.insert(std::string(at(i - 2).text));
        replace({i, close + 1}, payload);
        return close + 1;
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::size_t merge(const std::string& payload, std::size_t i, Range given, std::size_t close) {
        const std::string name(at(given.first).text);
        if (given.last == given.first + 1 && payloads_.contains(name)) {
            uses_.merge = true;
            replace({i, close + 1}, "cup_merge(" + payload + ", " + name + ")");
            return close + 1;
        }
        // merge({{"a", 1}}), merge(codeupipe::Payload({{"a", 1}})) and merge(Payload{{"a", 1}})
        std::size_t first = given.first;
        if (at(first).is("codeupipe") && at(first + 1).is("::")) first += 2;
        if (at(first).is("Payload")) ++first;
        if (at(first).is("(") && pair(first) + 1 == given.last) {
            given = {first + 1, given.last - 1};
            first = given.first;
        }
        if (!at(first).is("{") || pair(first) + 1 != given.last) {
            refuse(given.first,
                   "a merge of a Payload that this step did not make is not compiled. Merge a copy, or "
                   "{{\"key\", value}}");
        }
        uses_.merge = true;
        const std::vector<Range> entries = split({first + 1, given.last - 1});
        std::set<std::string> seen;
        std::size_t from = i;
        std::string start = "{ " + data_ + " cup_new; ";
        for (std::size_t n = 0; n < entries.size(); ++n) {
            const Range entry = entries[n];
            const auto parts =
                at(entry.first).is("{") ? split({entry.first + 1, entry.last - 1}) : std::vector<Range>();
            if (parts.size() != 2) refuse(entry.first, "write each entry of the merge as {\"key\", value}");
            if (!seen.insert(key(parts[0]).name).second)
                refuse(parts[0].first, "the key is two times in one merge. Keep one");
            replace({from, entry.first}, start);
            const bool last = n + 1 == entries.size();
            write("cup_new", parts[0], parts[1], {entry.first, parts[1].first}, {entry.last - 1, entry.last},
                  "; ");
            pending_.push_back(parts[1]);
            from = entry.last;
            start = "";
            if (last) break;
        }
        // The values are rewritten too: they can read the Payload.
        const std::vector<Range> values = std::exchange(pending_, {});
        for (Range value : values) {
            for (std::size_t at_value = value.first; at_value < value.last;) at_value = rewrite_at(at_value);
        }
        replace({from, close + 2}, start + "cup_merge(" + payload + ", cup_new); }");
        return close + 2;
    }

    // The other names of the class: its own, those of codeupipe, and those of the files.
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    void names(const std::string& name) {
        for (std::size_t i = type_->all.first; i < type_->all.last; ++i) {
            if (!at(i).is_word() || edited(i)) continue;
            if (at(i).is(type_->name)) {
                replace({i, i + 1}, name);
                continue;
            }
            const bool own =
                std::ranges::any_of(type_->variables, [&](const auto& one) { return at(i).is(one.name); }) ||
                std::ranges::any_of(type_->functions, [&](const auto& one) { return at(i).is(one.name); }) ||
                std::ranges::any_of(type_->classes, [&](const auto& one) { return at(i).is(one.name); });
            if (!own) i = other_name(*file_, type_->all, i, [&](Range range) { replace(range, ""); });
        }
    }

    // A name that is not of the class. all is the class or the function around it. drop takes tokens away. It
    // gives the index of the last token that it read.
    template <class Drop>
    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::size_t other_name(const SourceFile& file, Range all, std::size_t i, const Drop& drop) {
        const cup_syntax::Source& code = file.code;
        const Token& before = code.at(i == 0 ? code.tokens.size() : i - 1);
        if (before.is(".") || before.is("->")) return i;
        const std::string word(code.at(i).text);
        const bool scope = code.at(i + 1).is("::");
        if (word == "codeupipe" && scope) {
            const std::string_view used = code.at(i + 2).text;
            if (used != "Value") {
                throw Refusal(file, i,
                              used == "Payload"
                                  ? "the Payload is given to other code. Use it in the steps only"
                                  : "`codeupipe::" + std::string(used) + "` is not in plain code");
            }
            drop(Range{i, i + 2});
            uses_.value = uses_.value || used == "Value";
            return i + 2;
        }
        const bool nested = before.is("::") && i >= 2 && index_.is_namespace(code.at(i - 2).text);
        if (scope && index_.is_namespace(word) && (nested || !before.is("::"))) {
            // Without its namespace the name must still be the same one.
            std::size_t name = i;
            while (code.at(name + 1).is("::")) name += 2;
            if (declares(file, all, code.at(name).text)) {
                throw Refusal(file, name,
                              "`" + std::string(code.at(name).text) +
                                  "` is also a name in this code. Give one of them another name");
            }
            drop(Range{i, i + 2});
            return i + 1;
        }
        if (before.is("::") && !(i >= 2 && index_.is_namespace(code.at(i - 2).text))) return i;
        const std::vector<SourceIndex::Unit> units = index_.find_units(word);
        if (units.empty()) {
            if (word == "Payload" || word == "Pipeline") {
                throw Refusal(file, i, "`" + word + "` is given to other code. Use it in the steps only");
            }
            uses_.value = uses_.value || word == "Value";
            return i;
        }
        help(file, i, word, units);
        return i;
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    void help(const SourceFile& file, std::size_t i, const std::string& word,
              const std::vector<SourceIndex::Unit>& units) {
        static const std::set<std::string_view> taken{"Value",    "Number", "State",        "StepFailure",
                                                      "Observer", "run",    "run_observed", "error_message"};
        if (taken.contains(word) || word.starts_with("cup_")) {
            throw Refusal(file, i, "`" + word + "` is a name of the module too. Give it another name");
        }
        if (!uses_.helper_names.insert(word).second) return;
        for (const SourceIndex::Unit& unit : units) {
            if (!unit.role.empty())
                throw Refusal(file, i, "a step that uses another step is not compiled. Nest a pipeline");
            if (unit.is_variable_state) {
                throw Refusal(file, i, "`" + word + "` is a variable of the program. Use a constant");
            }
            if (unit.file != units[0].file) {
                throw Refusal(file, i, "`" + word + "` is declared in two files");
            }
            if (unit.scope != units[0].scope) {
                throw Refusal(file, i, "`" + word + "` is declared in two namespaces");
            }
            if (unit.keeps != 0) {
                throw Refusal(*unit.file, unit.keeps,
                              "`" + word + "` keeps a value between runs. Keep it in the Payload");
            }
            std::string text = unit_text(*unit.file, unit.all);
            uses_.includes.insert(unit.file->code.path);
            uses_.helpers.push_back(std::move(text));
        }
    }

    // cup: allow-plain part of LowerStepsFilter and TypeKeysFilter
    std::string unit_text(const SourceFile& file, Range all) {
        std::string out;
        std::size_t offset = file.code.at(all.first).offset;
        for (std::size_t i = all.first; i < all.last; ++i) {
            if (!file.code.at(i).is_word()) continue;
            const auto drop = [&](Range range) {
                out += file.code.slice(offset, file.code.at(range.first).offset);
                offset = file.code.at(range.last).offset;
            };
            i = other_name(file, all, i, drop);
        }
        return out + std::string(file.code.slice(offset, file.code.at(all.last - 1).end()));
    }

    const SourceIndex& index_;
    Keys& keys_;
    Uses& uses_;
    std::string data_;

    const SourceFile* file_ = nullptr;
    const cup_syntax::Class* type_ = nullptr;
    const cup_syntax::Function* method_ = nullptr;
    std::set<std::string> payloads_;
    std::map<std::string, std::string> settings_;
    std::vector<Edit> edits_;
    std::vector<Range> pending_;
};

}  // namespace cup_compile
