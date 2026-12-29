// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/refusal.hpp"

namespace cup_add {

/// Reads "<kind> <name> [dir] [--description TEXT]". The description can come before or after the others.
///
/// Reads args. Writes components (one) and directory.
struct ParseArgumentsFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        std::vector<std::string> rest;
        Component component;
        for (std::size_t i = 0; i < run.args.size(); ++i) {
            const std::string& arg = run.args[i];
            if (arg == "--description") {
                if (++i == run.args.size()) throw Refusal("--description needs a text after it.");
                component.description = run.args[i];
            } else if (arg.starts_with("--description=")) {
                component.description = arg.substr(arg.find('=') + 1);
            } else if (arg.starts_with("--")) {
                throw Refusal("Unknown option " + arg + ". The options are: --description, --layout.");
            } else {
                rest.push_back(arg);
            }
        }
        if (rest.empty())
            throw Refusal("codeupipe add needs a kind: filter, predicate, tap, hook or pipeline.");
        if (rest.size() == 1) throw Refusal("codeupipe add needs a name for the " + rest[0] + ".");
        if (rest.size() > 3)
            throw Refusal("Too many arguments: the arguments are a kind, a name and a directory.");
        component.kind = rest[0];
        component.name = rest[1];
        if (rest.size() == 3) run.directory = rest[2];
        run.components = {component};
    }
};

}  // namespace cup_add
