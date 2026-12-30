// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <filesystem>
#include <fstream>
#include <string>
#include <system_error>

#include "codeupipe/codeupipe.hpp"
#include "cup_add/add_run.hpp"
#include "cup_add/refusal.hpp"

namespace cup_add {

/// Makes the directories and writes the files. A file that exists is kept. When one cannot be written, those
/// that the run wrote are taken away: it writes all of them or none.
///
/// Reads root and components. Writes written and kept, component first.
struct WriteFilesFilter : codeupipe::FilterOf<AddRun> {
    void call(AddRun& run) const override {
        try {
            for (const Component& component : run.components) {
                write(run, component.component_path, component.component_text);
                write(run, component.test_path, component.test_text);
            }
        } catch (const Refusal&) {
            std::error_code ignored;
            for (const std::string& path : run.written)
                std::filesystem::remove(std::filesystem::path(run.root) / path, ignored);
            throw;
        }
    }

 private:
    static void write(AddRun& run, const std::string& path, const std::string& text) {
        const std::filesystem::path full = std::filesystem::path(run.root) / path;
        if (std::filesystem::exists(full)) {
            run.kept.push_back(path);
            return;
        }
        std::error_code error;
        std::filesystem::create_directories(full.parent_path(), error);
        if (error) throw Refusal("Cannot make the directory of " + path + ": " + error.message());
        std::ofstream file(full, std::ios::binary);
        if (!file) throw Refusal("Cannot write " + path + ".");
        run.written.push_back(path);
        file << text;
        file.close();
        if (!file) throw Refusal("Cannot write " + path + ".");
    }
};

}  // namespace cup_add
