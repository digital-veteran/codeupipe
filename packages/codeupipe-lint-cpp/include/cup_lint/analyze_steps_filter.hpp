// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <map>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"
#include "cup_lint/rules.hpp"
#include "cup_syntax/scanner.hpp"

namespace cup_lint {

/// Finds the steps that are not named classes at the top level of a file: CUP-A003, A005.
///
/// A step is the argument of add_filter, add_tap or add_pipeline, on any object. The two arguments of
/// add_valve are steps too. std::move and std::make_shared are looked through, and a name is followed to the
/// value that the same function gave it before the call. A parameter, a member, and the result of another
/// call are not followed.
///
/// Reads sources. Writes findings.
struct AnalyzeStepsFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        for (const auto& source : run.sources) {
            for (const cup_syntax::Function& function : source->declarations.functions) {
                check(*source, function, run.findings);
            }
            for (const cup_syntax::Class& type : source->declarations.classes)
                check(*source, type, run.findings);
        }
    }

 private:
    using Range = cup_syntax::Range;

    /// The body of one function, and the classes that it declares.
    struct Body {
        const LintSource& source;
        Range range;
        std::vector<std::string> local;

        const cup_syntax::Token& at(std::size_t index) const { return source.code.at(index); }
    };
    struct Verdict {
        std::string_view rule;
        std::string subject;
        std::string_view problem;
        std::size_t at;
    };

    static void check(const LintSource& source, const cup_syntax::Class& type,
                      std::vector<Finding>& findings) {
        for (const cup_syntax::Function& method : type.functions) check(source, method, findings);
        for (const cup_syntax::Class& inner : type.classes) check(source, inner, findings);
    }

    static void check(const LintSource& source, const cup_syntax::Function& function,
                      std::vector<Finding>& findings) {
        if (!function.body) return;
        const cup_syntax::Scanner scanner(source.code);
        Body body{source, *function.body, {}};
        for (const cup_syntax::Class& type : scanner.classes_in(body.range)) {
            body.local.push_back(type.name);
            check(source, type, findings);
        }
        static const std::map<std::string_view, std::vector<std::string_view>> calls{
            {"add_filter", {"Step"}},
            {"add_tap", {"Step"}},
            {"add_pipeline", {"Pipeline"}},
            {"add_valve", {"Predicate", "Step"}}};
        for (std::size_t i = body.range.first; i < body.range.last; ++i) {
            const auto call = calls.find(body.at(i).text);
            if (call == calls.end() || !body.at(i + 1).is("(")) continue;
            const std::vector<Range> given = scanner.split({i + 2, source.code.pairs.at(i + 1)});
            for (std::size_t n = 0; n < std::min(given.size(), call->second.size()); ++n) {
                const std::string_view noun = call->second[n];
                const auto verdict = classify(body, given[n], noun == "Pipeline", i, 0);
                if (!verdict) continue;
                const std::string what = std::string(noun == "Pipeline" ? "Step" : noun) + " `" +
                                         verdict->subject + "` " + std::string(verdict->problem);
                findings.push_back(make_finding(source, verdict->at, verdict->rule, what, body.at(i).line));
            }
        }
    }

    // What is wrong with a value as a step, if anything. A name is looked up before the token at from.
    static std::optional<Verdict> classify(const Body& body, Range value, bool pipeline, std::size_t from,
                                           int depth) {
        const Range whole = value;
        if (depth > 8 || value.empty()) return std::nullopt;
        if (body.at(value.first).is("std") && body.at(value.first + 1).is("::")) value.first += 2;
        if (body.at(value.first).is("move") && body.at(value.first + 1).is("(")) {
            return classify(body, {value.first + 2, value.last - 1}, pipeline, from, depth + 1);
        }
        if (value.last == value.first + 1 && body.at(value.first).is_word()) {
            return follow(body, value.first, pipeline, from, depth);
        }
        // T(..), T{..}, std::make_shared<T>(..), new T(..)
        if (body.at(value.first).is("new")) ++value.first;
        if (body.at(value.first).text.starts_with("make_") && body.at(value.first + 1).is("<"))
            value.first += 2;
        return of_type(body, value, whole, pipeline);
    }

    // The verdict for a value of the type that a range starts with.
    static std::optional<Verdict> of_type(const Body& body, Range type, Range whole, bool pipeline) {
        while (body.at(type.first).is("const")) ++type.first;
        std::size_t name = type.first;
        while (name + 2 < type.last && body.at(name + 1).is("::")) name += 2;
        const std::string text(body.at(name).text);
        const std::string subject = cup_syntax::line_of(body.source.code, whole);
        if (std::ranges::find(body.local, text) != body.local.end()) {
            return Verdict{"CUP-A003", subject, "is of a class that is declared in a function", whole.first};
        }
        if (pipeline && (text == "Pipeline" || text == "PipelineOf")) {
            return Verdict{"CUP-A005", subject, "is a plain Pipeline, nested as a step", whole.first};
        }
        return std::nullopt;
    }

    // The value that a name was given last, before the token at from.
    static std::optional<Verdict> follow(const Body& body, std::size_t name, bool pipeline, std::size_t from,
                                         int depth) {
        const std::string_view wanted = body.at(name).text;
        for (std::size_t i = from; i-- > body.range.first + 1;) {
            if (body.at(i).is("}")) {
                // A block that has ended: its names are not seen here.
                i = body.source.code.pairs.at(i);
                continue;
            }
            if (!body.at(i).is_word() || body.at(i).text != wanted) continue;
            const cup_syntax::Token &before = body.at(i - 1), &after = body.at(i + 1);
            const bool typed = (before.is_word() && !before.is("return")) || before.is(">") ||
                               before.is("&") || before.is("*");
            if (typed && (after.is("=") || after.is("(") || after.is("{") || after.is(";"))) {
                std::size_t first = i;
                while (first > body.range.first && !body.at(first - 1).is(";") &&
                       !body.at(first - 1).is("{") && !body.at(first - 1).is("}")) {
                    --first;
                }
                while (body.at(first).is("const")) ++first;
                if (!body.at(first).is("auto"))
                    return named(body, name, of_type(body, {first, i}, {first, i}, pipeline));
            } else if (!after.is("=") || typed || !(before.is(";") || before.is("{") || before.is("}"))) {
                continue;
            }
            std::size_t end = i + 2;
            while (end < from && !body.at(end).is(";")) {
                const auto pair = body.source.code.pairs.find(end);
                end = pair != body.source.code.pairs.end() && pair->second > end ? pair->second + 1 : end + 1;
            }
            return named(body, name, classify(body, {i + 2, end}, pipeline, i, depth + 1));
        }
        return std::nullopt;
    }

    static std::optional<Verdict> named(const Body& body, std::size_t name, std::optional<Verdict> verdict) {
        if (verdict) {
            verdict->subject = body.at(name).text;
            verdict->at = name;
        }
        return verdict;
    }
};

}  // namespace cup_lint
