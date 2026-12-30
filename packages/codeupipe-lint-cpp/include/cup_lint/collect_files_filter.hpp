// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <array>
#include <filesystem>
#include <string>
#include <string_view>
#include <system_error>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"

namespace cup_lint {

/// Gives the C++ files under the given paths, in the order of their names.
///
/// It skips the directories testdata, vendor and third_party, each directory whose name starts with "." or
/// "_", and each directory that CMake builds in (it has a CMakeCache.txt).
///
/// Reads paths. Writes files, and errors for a path that is not there.
struct CollectFilesFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        namespace fs = std::filesystem;
        for (const std::string& root : run.paths) {
            std::error_code error;
            if (fs::is_directory(root, error)) {
                walk(root, run);
            } else if (!fs::exists(root, error)) {
                run.errors.push_back(root + ": no such file or directory");
            } else if (is_cpp(root)) {
                run.files.push_back(fs::path(root).lexically_normal().generic_string());
            }
        }
    }

 private:
    static bool is_cpp(const std::filesystem::path& path) {
        constexpr std::array<std::string_view, 8> endings{".hpp", ".cpp", ".h",   ".cc",
                                                          ".hh",  ".cxx", ".hxx", ".ipp"};
        return std::ranges::find(endings, path.extension().string()) != endings.end();
    }

    static bool skipped(const std::filesystem::path& directory) {
        const std::string name = directory.filename().string();
        return name == "testdata" || name == "vendor" || name == "third_party" || name.starts_with(".") ||
               name.starts_with("_") || std::filesystem::exists(directory / "CMakeCache.txt");
    }

    static void walk(const std::filesystem::path& directory, LintRun& run) {
        std::vector<std::filesystem::directory_entry> entries;
        std::error_code error;
        for (const auto& entry : std::filesystem::directory_iterator(directory, error))
            entries.push_back(entry);
        if (error) run.errors.push_back(directory.generic_string() + ": cannot be read");
        std::ranges::sort(entries);
        for (const auto& entry : entries) {
            if (entry.is_symlink() && entry.is_directory()) continue;
            if (entry.is_directory()) {
                if (!skipped(entry.path())) walk(entry.path(), run);
            } else if (is_cpp(entry.path())) {
                run.files.push_back(entry.path().lexically_normal().generic_string());
            }
        }
    }
};

}  // namespace cup_lint
