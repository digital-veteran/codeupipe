// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// codeupipe-lint checks C++ code that uses codeupipe.
//
//     codeupipe-lint [--exclude GLOB] [--disable RULE] [--strict] [--config FILE] [--rules] [paths...]
//
// With no paths, they come from the lint section of cup.config.json. Exit code: 0 no findings, 1 findings, 2
// a path could not be read or the arguments cannot be used. A warning does not make the exit code 1, unless
// --strict is given.
#include <exception>
#include <iostream>
#include <optional>
#include <stdexcept>
#include <string>
#include <vector>

#include "cup_lint/lint_config.hpp"
#include "cup_lint/lint_pipeline.hpp"

namespace {

struct Arguments {
    cup_lint::LintRun run;
    std::string config;
    bool rules = false;
};

// cup: allow-plain the entry of the program: it reads the arguments
Arguments parse(const std::vector<std::string>& given) {
    Arguments out;
    for (std::size_t i = 0; i < given.size(); ++i) {
        const std::string& arg = given[i];
        if (!arg.starts_with("--")) {
            out.run.paths.push_back(arg);
            continue;
        }
        const std::size_t equals = arg.find('=');
        const std::string name = arg.substr(0, equals);
        const auto value = [&]() -> std::string {
            if (equals != std::string::npos) return arg.substr(equals + 1);
            if (++i >= given.size()) throw std::invalid_argument("option '" + name + "' needs a value");
            return given[i];
        };
        if (name == "--exclude") {
            out.run.exclude.push_back(value());
        } else if (name == "--disable") {
            out.run.disable.push_back(value());
        } else if (name == "--config") {
            out.config = value();
        } else if (arg == "--rules") {
            out.rules = true;
        } else if (arg == "--strict") {
            out.run.strict = true;
        } else {
            throw std::invalid_argument("unknown option '" + arg + "'");
        }
    }
    return out;
}

// The config file stands in for the arguments only when no paths are given: a path that someone names is
// checked, whatever the file says.
// cup: allow-plain the entry of the program: it reads the config file
void add_config(Arguments& arguments) {
    const std::string file = arguments.config.empty() ? cup_lint::config_name : arguments.config;
    const std::optional<cup_lint::LintConfig> config = cup_lint::read_lint_config(file);
    if (!config && !arguments.config.empty()) throw std::invalid_argument(file + ": no such file");
    if (!config) return;
    arguments.run.paths = config->paths;
    if (arguments.run.exclude.empty()) arguments.run.exclude = config->exclude;
    if (arguments.run.disable.empty()) arguments.run.disable = config->disable;
}

// cup: allow-plain the entry of the program: it reads the arguments, runs the pipeline and prints the result
int run(const std::vector<std::string>& given) {
    Arguments arguments = parse(given);
    if (arguments.rules) {
        for (const cup_lint::Rule& rule : cup_lint::rules) std::cout << rule.id << "  " << rule.slug << "\n";
        return 0;
    }
    if (arguments.run.paths.empty()) add_config(arguments);
    if (arguments.run.paths.empty()) {
        throw std::invalid_argument(std::string("give at least one path, or list them under lint.paths in ") +
                                    cup_lint::config_name);
    }
    for (const std::string& id : arguments.run.disable) {
        if (cup_lint::rule_of(id) == nullptr) {
            throw std::invalid_argument("no such rule: " + id + " (the rules are listed by --rules)");
        }
    }
    const cup_lint::LintRun out = cup_lint::LintPipeline().run(arguments.run);
    std::cout << out.report << "\n";
    std::cerr << out.error_report;
    return out.exit_code;
}

}  // namespace

int main(int argc, char** argv) {
    try {
        return run({argv + 1, argv + argc});
    } catch (const std::exception& error) {
        std::cerr << "error: " << error.what() << "\n";
        return 2;
    }
}
