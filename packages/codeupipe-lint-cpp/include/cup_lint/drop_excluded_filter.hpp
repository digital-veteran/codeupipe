// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
#pragma once

#include <algorithm>
#include <string>
#include <string_view>

#include "codeupipe/codeupipe.hpp"
#include "cup_lint/lint_run.hpp"

namespace cup_lint {

/// Drops the files that match a glob of exclude (cup.config.json and --exclude).
///
/// A glob follows Python's fnmatch, as in the other linters. "*" is any text, a "/" too. "?" is one
/// character.
/// "[abc]" is one of the characters, "[a-z]" is a range, and "[!a]" is any character but those.
///
/// Reads exclude and files. Writes files.
struct DropExcludedFilter : codeupipe::FilterOf<LintRun> {
    void call(LintRun& run) const override {
        std::erase_if(run.files, [&](const std::string& file) {
            return std::ranges::any_of(run.exclude, [&](std::string pattern) {
#ifdef _WIN32
                std::ranges::replace(pattern, '\\', '/');
#endif
                return matches(file, pattern);
            });
        });
    }

    static bool matches(std::string_view path, std::string_view pattern) {
        if (pattern.empty()) return path.empty();
        if (pattern[0] == '*') {
            for (std::size_t skip = 0; skip <= path.size(); ++skip) {
                if (matches(path.substr(skip), pattern.substr(1))) return true;
            }
            return false;
        }
        if (path.empty()) return false;
        if (pattern[0] == '[') {
            // With no "]" the bracket is a plain character.
            // A "]" that is the first in the brackets is one of the characters.
            const std::size_t first = pattern.starts_with("[!") ? 3 : 2;
            if (const std::size_t end = pattern.find(']', first); end != std::string_view::npos) {
                std::string_view set = pattern.substr(1, end - 1);
                const bool negated = set.starts_with("!");
                if (negated) set.remove_prefix(1);
                return in_set(path[0], set) != negated && matches(path.substr(1), pattern.substr(end + 1));
            }
        }
        return (pattern[0] == '?' || pattern[0] == path[0]) && matches(path.substr(1), pattern.substr(1));
    }

 private:
    static bool in_set(char c, std::string_view set) {
        for (std::size_t at = 0; at < set.size(); ++at) {
            if (at + 2 < set.size() && set[at + 1] == '-') {
                if (set[at] <= c && c <= set[at + 2]) return true;
                at += 2;
            } else if (set[at] == c) {
                return true;
            }
        }
        return false;
    }
};

}  // namespace cup_lint
