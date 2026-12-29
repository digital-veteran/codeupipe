// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <array>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <string>
#include <string_view>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_syntax/scanner.hpp"
#include "cup_syntax/tokenizer.hpp"

namespace cup_add {

/// Finds the pipeline files that were kept, and whose steps are not those of the layout. A step is its call
/// and the class names in it, in order: the arguments and the comments do not count.
///
/// Reads root, components and kept. Writes stale.
struct StalePipelinesFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        for (const Component& component : run.components) {
            const bool kept = std::ranges::find(run.kept, component.component_path) != run.kept.end();
            if (component.kind != "pipeline" || !kept) continue;
            std::ifstream file(std::filesystem::path(run.root) / component.component_path, std::ios::binary);
            const std::string text{std::istreambuf_iterator<char>(file), {}};
            if (!has_steps(text, component.calls)) run.stale.push_back(component.component_path);
        }
    }

    static bool has_steps(const std::string& text, const std::vector<StepCall>& calls) {
        try {
            return steps_of(text) == calls;
        } catch (const cup_syntax::SyntaxError&) {
            return false;
        }
    }

 private:
    static std::vector<StepCall> steps_of(const std::string& text) {
        constexpr std::array<std::string_view, 5> methods{"add_filter", "add_valve", "add_tap",
                                                          "add_pipeline", "use_hook"};
        const cup_syntax::Source source = cup_syntax::Tokenizer::read("", text);
        const cup_syntax::Scanner scanner(source);
        std::vector<StepCall> found;
        for (std::size_t i = 0; i + 1 < source.tokens.size(); ++i) {
            if (std::ranges::find(methods, source.at(i).text) == methods.end() || !source.at(i + 1).is("("))
                continue;
            StepCall call{std::string(source.at(i).text), {}};
            for (cup_syntax::Range part : scanner.split({i + 2, source.pairs.at(i + 1)})) {
                // The class is the last name before "(", "{" or, in std::make_shared<T>, ">".
                std::size_t at = part.first;
                while (at < part.last && !source.at(at).is("(") && !source.at(at).is("{") &&
                       !source.at(at).is(">"))
                    ++at;
                call.types.emplace_back(source.at(at - 1).text);
            }
            found.push_back(call);
        }
        return found;
    }
};

}  // namespace cup_add
