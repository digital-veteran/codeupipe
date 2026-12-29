// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <array>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>

#include "cup_lint/finding.hpp"
#include "cup_lint/lint_source.hpp"

namespace cup_lint {

/// One rule: its id, its short name, what to do about a finding, and whether a finding is a warning.
struct Rule {
    std::string_view id;
    std::string_view slug;
    std::string_view fix;
    bool warning;
};

/// The rules. The ids are those of the other linters. A rule that the C++ compiler checks (CUP-A001, A002,
/// A008, A009, I001) is not here.
inline constexpr std::array<Rule, 10> rules{{
    {"CUP-A003", "local-type-step",
     "Declare it at the top level of a file as a named class that derives from codeupipe::Filter (or Tap, "
     "Predicate, Pipeline), so it can be tested on its own.",
     false},
    {"CUP-A005", "unnamed-pipeline-step",
     "A nested pipeline must be a named pipeline (a class that derives from codeupipe::Pipeline, nested as "
     "add_pipeline(UserOnboardingPipeline())), named like a filter. A plain Pipeline can only run at the top "
     "level.",
     false},
    {"CUP-I000", "parse-error", "Fix the syntax error so the file can be checked.", false},
    {"CUP-I003", "state-read-in-step",
     "A Filter's result and a Valve's decision must depend only on the Payload. Put what the step needs into "
     "the "
     "Payload, or observe State from a Tap or a Hook.",
     false},
    {"CUP-I004", "write-outside-filter",
     "Only a Filter writes to the Payload. A Tap, a Predicate and a Hook read it: move the write into a "
     "Filter.",
     false},
    {"CUP-I005", "one-primitive-per-file",
     "Give each Filter, Predicate, Tap, Hook and named Pipeline its own file, so it can be tested alone and "
     "used "
     "again. The pipeline file is where they come together.",
     false},
    {"CUP-I006", "primitive-file-name",
     "The file name of a primitive is its class name in snake_case, so one name gives the other.", false},
    {"CUP-I007", "primitive-role-suffix",
     "A primitive's class name ends with its role (Filter, Tap, Hook, Predicate, Pipeline), so the name "
     "tells what "
     "the class is.",
     false},
    {"CUP-I008", "logic-outside-primitive",
     "Write it as a primitive, so that the pipeline has the logic and it can be tested as a step. For logic "
     "that "
     "must be plain code, say why: // cup: allow-plain <reason>",
     true},
    {"CUP-I009", "marker-allows-nothing",
     "Remove it, or put it on the line of the finding that it is for. A comment that allows nothing says "
     "that the "
     "code has an exception that it does not have.",
     true},
}};

/// The rule with the id, or a null pointer.
// cup: allow-plain shared by the analysis Filters: a rule and its finding
inline const Rule* rule_of(std::string_view id) {
    for (const Rule& rule : rules) {
        if (rule.id == id) return &rule;
    }
    return nullptr;
}

/// A finding of a rule. Its message reads "<what>. <fix>".
// cup: allow-plain shared by the analysis Filters: a rule and its finding
inline Finding make_finding(const std::string& path, int line, int col, std::string_view id,
                            const std::string& what, int call_line = 0) {
    const Rule* rule = rule_of(id);
    if (rule == nullptr) throw std::logic_error("not a rule of this linter: " + std::string(id));
    return {path,
            line,
            col,
            std::string(id),
            std::string(rule->slug),
            what + ". " + std::string(rule->fix),
            call_line == line ? 0 : call_line,
            rule->warning};
}

/// A finding at a token of source.
inline Finding make_finding(const LintSource& source, std::size_t token, std::string_view id,
                            const std::string& what, int call_line = 0) {
    const cup_syntax::Token& at = source.code.at(token);
    return make_finding(source.code.path, at.line, at.col, id, what, call_line);
}

}  // namespace cup_lint
