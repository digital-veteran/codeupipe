// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <string>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/refusal.hpp"

namespace cup_add {

/// Finds the file after --layout, or in --layout=FILE.
///
/// Reads args. Writes layout_path.
struct ParseLayoutArgumentsFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        for (std::size_t i = 0; i < run.args.size(); ++i) {
            const std::string& arg = run.args[i];
            if (arg == "--layout") {
                if (++i == run.args.size()) throw Refusal("--layout needs a file after it.");
                run.layout_path = run.args[i];
            } else if (arg.starts_with("--layout=")) {
                run.layout_path = arg.substr(arg.find('=') + 1);
            } else {
                throw Refusal("--layout takes no kind, name, dir or --description: they are in the layout.");
            }
        }
    }
};

}  // namespace cup_add
