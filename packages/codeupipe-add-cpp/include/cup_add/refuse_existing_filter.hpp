// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <filesystem>
#include <string>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/refusal.hpp"

namespace cup_add {

/// Refuses, with exit code 1, when one of the files exists: a file is never overwritten.
///
/// Reads root and components.
struct RefuseExistingFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        std::string found;
        for (const Component& component : run.components) {
            for (const std::string& path : {component.component_path, component.test_path}) {
                if (std::filesystem::exists(std::filesystem::path(run.root) / path)) {
                    found += (found.empty() ? "" : "\n") + path + " exists";
                }
            }
        }
        if (!found.empty()) throw Refusal(found, 1);
    }
};

}  // namespace cup_add
