// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <map>
#include <memory>
#include <set>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_compile/compile_run.hpp"
#include "cup_compile/literals.hpp"
#include "cup_compile/refusal.hpp"
#include "cup_compile/source_index.hpp"
#include "cup_syntax/scanner.hpp"

namespace cup_compile {

/// Finds the pipeline and its steps, from the calls in its constructor.
///
/// Reads sources and pipeline. Writes plan.
struct ResolvePipelineFilter : codeupipe::FilterOf<CompileRun> {
    void call(CompileRun& run) const override {
        const SourceIndex index(run.sources);
        run.plan = Reader(index).pipeline(run.pipeline, nullptr, 0, {});
    }

 private:
    using Range = cup_syntax::Range;

    /// The class and the arguments of T(..), T{..} or std::make_shared<T>(..).
    struct Made {
        std::string type;
        std::string scope;
        std::vector<Range> arguments;
        std::size_t at = 0;
    };

    class Reader {
     public:
        explicit Reader(const SourceIndex& index) : index_(index) {}

        PipelinePlan pipeline(const std::string& name, const SourceFile* used_in, std::size_t used_at,
                              std::vector<std::string> path) {
            const auto refuse = [&](const std::string& message) {
                return used_in ? Refusal(*used_in, used_at, message) : Refusal(message);
            };
            if (std::ranges::find(path, name) != path.end())
                throw refuse("`" + name + "` is nested in itself");
            path.push_back(name);
            const auto found = index_.find_class(name);
            if (!found)
                throw refuse("`" + name +
                             "` has no source in the paths. Give the file of the pipeline and of each step");
            const SourceFile& file = *found->file;
            const cup_syntax::Class& type = *found->type;
            const std::string role = SourceIndex::role_of(type);
            if (role == "PipelineOf") {
                throw Refusal(file, type.name_at, "only a pipeline that carries a Payload is compiled");
            }
            if (role != "Pipeline") {
                throw Refusal(file, type.name_at, "`" + name + "` does not derive from codeupipe::Pipeline");
            }
            if (!type.variables.empty()) {
                throw Refusal(file, type.variables[0].name_at,
                              "a pipeline with members is not compiled. Keep the data in the Payload");
            }
            PipelinePlan plan;
            plan.name = name;
            for (const cup_syntax::Function& function : type.functions) {
                if (function.name != name) {
                    if (function.name[0] == '~') continue;
                    throw Refusal(file, function.name_at, "a pipeline only adds steps, in its constructor");
                }
                if (!function.parameters.empty() || !function.initializers.empty()) {
                    throw Refusal(file, function.name_at,
                                  "a pipeline with settings is not compiled. Write them in its constructor");
                }
                if (!function.body) {
                    if (cup_syntax::line_of(file.code, function.all).find("default") != std::string::npos)
                        continue;
                    throw Refusal(file, function.name_at,
                                  "the body of the constructor is not in the class. Write it there");
                }
                steps(found->file, *function.body, plan, path);
            }
            return plan;
        }

     private:
        void steps(const SourcePtr& file, Range body, PipelinePlan& plan,
                   const std::vector<std::string>& path) {
            const cup_syntax::Source& code = file->code;
            names_.clear();
            std::map<std::string, int> uses;
            for (std::size_t i = body.first; i < body.last;) {
                if (code.at(i).is(";")) {
                    ++i;
                    continue;
                }
                std::size_t end = i;
                while (end < body.last && !code.at(end).is(";")) {
                    end = opens(code, end) ? code.pairs.at(end) + 1 : end + 1;
                }
                statement(file, {i, end}, plan, uses, path);
                i = end + 1;
            }
        }

        static bool opens(const cup_syntax::Source& code, std::size_t i) {
            return code.at(i).is("(") || code.at(i).is("{") || code.at(i).is("[");
        }

        void statement(const SourcePtr& file, Range range, PipelinePlan& plan,
                       std::map<std::string, int>& uses, const std::vector<std::string>& path) {
            const cup_syntax::Source& code = file->code;
            const std::size_t first = range.first;
            if (code.at(first).is("this") && code.at(first + 1).is("->")) range.first += 2;
            const std::string method(code.at(range.first).text);
            const auto refuse = [&](const std::string& message) { return Refusal(*file, first, message); };
            if (!code.at(range.first + 1).is("(") || code.pairs.at(range.first + 1) + 1 != range.last) {
                // const auto step = DiscountFilter(0.1);
                std::size_t equals = range.first;
                while (equals < range.last && !code.at(equals).is("=") && !opens(code, equals)) ++equals;
                if (!code.at(equals).is("=") || equals < range.first + 2 || !code.at(equals - 1).is_word()) {
                    throw refuse("the constructor of a pipeline only adds steps");
                }
                names_[std::string(code.at(equals - 1).text)] = {{equals + 1, range.last},
                                                                 cast(code, {range.first, equals - 1})};
                return;
            }
            const std::vector<Range> given =
                cup_syntax::Scanner(code).split({range.first + 2, code.pairs.at(range.first + 1)});
            if (method == "observe") {
                // Timing is a choice of the caller of the module.
                const bool plain = std::ranges::all_of(given, [&](Range one) {
                    return one.last == one.first + 1 &&
                           (code.at(one.first).is("true") || code.at(one.first).is("false"));
                });
                if (!plain || (given.size() > 1 && code.at(given[1].first).is("true"))) {
                    throw refuse(
                        "lineage is not compiled: plain data has none. Turn it off, or run the pipeline "
                        "itself");
                }
                return;
            }
            const std::size_t wanted = method == "add_valve" ? 2 : 1;
            const bool known = method == "add_filter" || method == "add_valve" || method == "add_tap" ||
                               method == "add_pipeline" || method == "use_hook";
            if (!known || given.size() != wanted)
                throw refuse("the constructor of a pipeline only adds steps");
            if (method == "use_hook") {
                if (path.size() > 1) {
                    throw refuse("a Hook on a nested pipeline is not compiled. Add it to the outer pipeline");
                }
                plan.hooks.push_back(step(file, made(file, given[0]), "Hook"));
                return;
            }
            PlannedStep planned;
            if (method == "add_valve") {
                planned.kind = PlannedStep::Kind::valve;
                const Made predicate = made(file, given[0]);
                if (predicate.type == "KeyPredicate" && !index_.find_class("KeyPredicate")) {
                    planned.ask = ask(*file, predicate);
                } else {
                    planned.predicate = step(file, predicate, "Predicate");
                }
                planned.step = step(file, made(file, given[1]), "Filter");
            } else if (method == "add_pipeline") {
                planned.kind = PlannedStep::Kind::pipeline;
                const Made nested = made(file, given[0]);
                if (!nested.arguments.empty()) throw refuse("a pipeline with settings is not compiled");
                if (nested.type == "Pipeline") {
                    throw refuse("a plain Pipeline is not compiled as a step. Nest a named pipeline");
                }
                const auto names = names_;
                planned.nested =
                    std::make_shared<PipelinePlan>(pipeline(nested.type, file.get(), nested.at, path));
                names_ = names;
                planned.label = nested.type;
            } else {
                const bool tap = method == "add_tap";
                planned.kind = tap ? PlannedStep::Kind::tap : PlannedStep::Kind::filter;
                planned.step = step(file, made(file, given[0]), tap ? "Tap" : "Filter");
            }
            if (planned.label.empty()) planned.label = planned.step.type->name;
            if (const int count = ++uses[planned.label]; count > 1)
                planned.label += "#" + std::to_string(count);
            plan.steps.push_back(std::move(planned));
        }

        // "static_cast<int>" for "const int", and "" for a type that is not a number or a bool.
        static std::string cast(const cup_syntax::Source& code, Range type) {
            static const std::set<std::string_view> numbers{"double", "float",    "int",    "long", "short",
                                                            "bool",   "unsigned", "signed", "char"};
            std::string words;
            for (std::size_t i = type.first; i < type.last; ++i) {
                if (code.at(i).is("const") || code.at(i).is("constexpr")) continue;
                if (!numbers.contains(code.at(i).text)) return "";
                words += (words.empty() ? "" : " ") + std::string(code.at(i).text);
            }
            return words.empty() ? "" : "static_cast<" + words + ">";
        }

        Made made(const SourcePtr& file, Range value, int depth = 0) const {
            const cup_syntax::Source& code = file->code;
            const Refusal wrong(*file, value.first, "make each step as T(..), with its settings as literals");
            if (depth > 8 || value.empty()) throw wrong;
            if (code.at(value.first).is("std") && code.at(value.first + 1).is("::")) value.first += 2;
            if (code.at(value.first).is("move") && code.at(value.first + 1).is("(") &&
                code.pairs.at(value.first + 1) + 1 == value.last) {
                return made(file, {value.first + 2, value.last - 1}, depth + 1);
            }
            if (value.last == value.first + 1) {
                const auto found = names_.find(std::string(code.at(value.first).text));
                if (found == names_.end()) throw wrong;
                return made(file, found->second.value, depth + 1);
            }
            const bool shared = code.at(value.first).is("make_shared") && code.at(value.first + 1).is("<");
            if (shared) value.first += 2;
            if (code.at(value.first).is("const")) ++value.first;
            Made out;
            out.at = value.first;
            std::size_t i = value.first;
            while (code.at(i).is_word() && code.at(i + 1).is("::")) {
                out.scope = code.at(i).text;
                i += 2;
            }
            if (!code.at(i).is_word()) throw wrong;
            out.type = code.at(i).text;
            ++i;
            if (shared) {
                if (!code.at(i).is(">")) throw wrong;
                ++i;
            }
            if (!(code.at(i).is("(") || code.at(i).is("{")) || code.pairs.at(i) + 1 != value.last)
                throw wrong;
            out.arguments = cup_syntax::Scanner(code).split({i + 1, code.pairs.at(i)});
            return out;
        }

        StepUse step(const SourcePtr& file, const Made& made, const std::string& role) const {
            const auto found = index_.find_class(made.type);
            if (!found) {
                // T() of a function is a step that only a run of the code can know.
                if (!index_.find_units(made.type).empty()) {
                    throw Refusal(*file, made.at, "make each step as T(..), with its settings as literals");
                }
                throw Refusal(*file, made.at,
                              "`" + made.type + "` has no source in the paths. Give the file of each step");
            }
            const std::string of = SourceIndex::role_of(*found->type);
            if (of != role) {
                throw Refusal(*file, made.at,
                              of == role + "Of"
                                  ? "only a step for a Payload is compiled"
                                  : "`" + made.type + "` does not derive from codeupipe::" + role);
            }
            if (found->type->is_template)
                throw Refusal(*file, made.at, "a step that is a template is not compiled");
            StepUse use{found->file, found->type, {}, file, made.at, ""};
            for (Range argument : made.arguments) use.arguments.push_back(literal(*file, argument));
            return use;
        }

        // The code of an argument, which can use literals, constants and the types of the standard library.
        std::string literal(const SourceFile& file, Range range) const {
            static const std::set<std::string_view> types{
                "std",   "string", "string_view", "vector",  "map",          "set",     "pair",      "true",
                "false", "less",   "nullptr",     "double",  "int",          "bool",    "codeupipe", "Value",
                "List",  "Map",    "chrono",      "seconds", "milliseconds", "minutes", "hours",     "array"};
            std::string out;
            for (std::size_t i = range.first; i < range.last; ++i) {
                const cup_syntax::Token& token = file.code.at(i);
                const std::string word(token.text);
                if (i > range.first && token.offset > file.code.at(i - 1).end()) out += " ";
                if (const auto name = names_.find(word); token.is_word() && name != names_.end()) {
                    out += name->second.cast + "(" + literal(file, name->second.value) + ")";
                    continue;
                }
                if (token.is_word() && !types.contains(word) && !index_.is_namespace(word)) {
                    const auto units = index_.find_units(word);
                    const bool function = file.code.at(i + 1).is("(") && !index_.find_class(word);
                    if (units.empty() || function) {
                        throw Refusal(
                            file, i,
                            "write each setting of a step as a literal, or as a constant of the files");
                    }
                }
                if (token.is("[") || token.is("->") || token.is(".")) {
                    throw Refusal(file, i,
                                  "write each setting of a step as a literal, or as a constant of the files");
                }
                out += word;
            }
            return out;
        }

        KeyAsk ask(const SourceFile& file, const Made& made) const {
            const cup_syntax::Source& code = file.code;
            const auto key = made.arguments.empty() ? std::nullopt : key_text(file, made.arguments[0]);
            if (!key) throw Refusal(file, made.at, "the key of a KeyPredicate is not text in the code");
            KeyAsk out{*key, ""};
            if (made.arguments.size() > 1) {
                static const std::set<std::string_view> known{"any",    "null", "boolean", "number",
                                                              "string", "list", "map"};
                out.type = code.at(made.arguments[1].last - 1).text;
                if (!known.contains(out.type))
                    throw Refusal(file, made.at, "the type of a KeyPredicate is not a KeyType");
                if (out.type == "any") out.type.clear();
            }
            return out;
        }

        std::optional<std::string> key_text(const SourceFile& file, Range range) const {
            if (range.last != range.first + 1) return std::nullopt;
            const cup_syntax::Token& token = file.code.at(range.first);
            if (const auto text = text_of(token)) return text;
            if (const auto local = names_.find(std::string(token.text)); local != names_.end()) {
                return key_text(file, local->second.value);
            }
            const auto constant = index_.find_variable(std::string(token.text));
            if (!constant || constant->variable->value.last != constant->variable->value.first + 1 ||
                !SourceIndex::is_constant(*constant->file, *constant->variable)) {
                return std::nullopt;
            }
            return text_of(constant->file->code.at(constant->variable->value.first));
        }

        const SourceIndex& index_;
        /// A name of the constructor: "const int count = 2;". cast is for a number: its type can change it.
        struct Named {
            Range value;
            std::string cast;
        };
        std::map<std::string, Named> names_;
    };
};

}  // namespace cup_compile
