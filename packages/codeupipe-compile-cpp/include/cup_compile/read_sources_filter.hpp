// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <array>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <memory>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "codeupipe/codeupipe.hpp"
#include "cup_compile/compile_run.hpp"
#include "cup_compile/refusal.hpp"
#include "cup_syntax/scanner.hpp"
#include "cup_syntax/tokenizer.hpp"

namespace cup_compile {

/// Reads the files. Of a directory it reads each C++ file, and not those of the directories in it.
///
/// Reads paths. Writes sources. A path that cannot be read is a std::runtime_error, not a Refusal.
struct ReadSourcesFilter : codeupipe::FilterOf<CompileRun> {
    void call(CompileRun& run) const override {
        namespace fs = std::filesystem;
        std::vector<std::string> files;
        for (const std::string& path : run.paths) {
            if (!fs::exists(path)) throw std::runtime_error(path + ": no such file or directory");
            if (!fs::is_directory(path)) {
                files.push_back(fs::path(path).generic_string());
                continue;
            }
            for (const auto& entry : fs::directory_iterator(path)) {
                constexpr std::array<std::string_view, 7> endings{".hpp", ".cpp", ".h",  ".cc",
                                                                  ".hh",  ".cxx", ".hxx"};
                const std::string ending = entry.path().extension().string();
                if (std::ranges::find(endings, ending) != endings.end())
                    files.push_back(entry.path().generic_string());
            }
        }
        std::ranges::sort(files);
        const auto same = std::ranges::unique(files);
        files.erase(same.begin(), same.end());
        for (const std::string& path : files) run.sources.push_back(read(path));
    }

 private:
    static SourcePtr read(const std::string& path) {
        std::ifstream file(path, std::ios::binary);
        if (!file) throw std::runtime_error(path + ": cannot be read");
        try {
            auto source = std::make_shared<SourceFile>();
            std::string text(std::istreambuf_iterator<char>(file), {});
            // The module has one kind of line end, also from a checkout of Windows.
            for (auto at = text.find("\r\n"); at != std::string::npos; at = text.find("\r\n", at))
                text.erase(at, 1);
            source->code = cup_syntax::Tokenizer::read(path, std::move(text));
            source->declarations = cup_syntax::Scanner(source->code).file();
            return source;
        } catch (const cup_syntax::SyntaxError& error) {
            throw Refusal(path + ":" + std::to_string(error.line) + ":" + std::to_string(error.col) + ": " +
                          error.what());
        }
    }
};

}  // namespace cup_compile
